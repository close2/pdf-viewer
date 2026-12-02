/*
 * pdfworker.cpp — RFC 0003's KIO face.
 *
 * Read `pdfworker.h` first for what this is and is not. Three decisions live in this file and
 * nowhere else, because they are about KIO rather than about PDF:
 *
 * 1. WHICH KIO ERROR A REFUSAL BECOMES, and it is not what RFC 0003 section 5.3 predicted.
 *    The section says "KIO reports refusals as ERR_UNSUPPORTED_ACTION / ERR_WRITE_ACCESS_DENIED
 *    with the sentence" — and KIO does not work that way: for almost every code, the string a
 *    worker returns is a *parameter* substituted into KIO's own canned message, so
 *    `ERR_WRITE_ACCESS_DENIED` with our sentence renders as "Could not write to <two lines about
 *    why a page's text is not a byte stream>". The sentence is the whole point of section 5.3, so
 *    where it carries the reason we use `ERR_WORKER_DEFINED`, whose string KIO shows verbatim.
 *    Four errnos keep a canned code because KIO's own words for them are true and shorter than
 *    ours: ENOENT, EEXIST, EISDIR and ENOTDIR. See `refused` below.
 *
 * 2. A LISTING DOES NOT STAT. RFC 0003 section 5.5: "[d]irectory listings are cheap — names and
 *    types come from the document's structure — and file managers stat lazily, so browsing stays
 *    fast and the cost lands on the first touch of each file". A `listDir` that filled in
 *    UDS_SIZE would render every page of the document to answer `ls`.
 *
 * 3. A COMMIT'S WARNINGS ARE SHOWN, AND WITH `warning()` RATHER THAN `messageBox()`. Deleting a
 *    page always produces one — §7.5.6 leaves the bytes in the file — so a modal box per `rm`
 *    would be a face nobody keeps installed. `warning()` is KIO's non-modal channel and is what
 *    "the operation proceeded, and here is what the document said" wants. The modal channel is
 *    for a *question*, and a question is what CLAUDE.md principle 3's *ask* level is —
 *    `mayProceed` below, and decision 4.
 *
 * 4. THE *ASK* LEVEL, AND THE LEVEL THIS FACE OPENS AT. Since ADR 0874 the question can be asked
 *    before the operation is committed to: `quorra_vfs_consult` says whether the verb would be
 *    restricted and hands back the sentence, `messageBox` puts it to the person, `quorra_vfs_answer`
 *    carries the answer back, and the verb then runs unchanged. This is the face ADR 0869 said
 *    was worth building for exactly this: a FUSE mount returns EPERM into a log nobody reads,
 *    and Dolphin shows the question in a dialogue.
 *
 *    Which level the mount opens at is the reader's, and there is no configuration user
 *    interface in this face to choose one — so the one channel a KIO worker has is the
 *    environment it is started in: `PDF_KIO_RESTRICTIONS` takes off, on, ask or warn, and OFF is
 *    the default because CLAUDE.md says a document's restrictions are the reader's to set and
 *    that turning them off "shall always be possible". A word this face does not know is a
 *    refusal rather than a guess, for the same reason the boundary refuses an unknown number.
 *
 * 5. ONE ENTRY FOR A NAME, WHETHER LISTED OR STATTED. `entryFor` builds both, so the access bits
 *    a file manager's view shows (from the listing) and the ones its properties dialogue shows
 *    (from a stat) cannot disagree, and each carries the document's own time, owner and group:
 *    every name here is derived from that one file (ADR 4157).
 *
 * 6. A COMMIT IS ANNOUNCED. A name here is a position, so a commit renames everything after it,
 *    and RFC 0003 section 5.4 makes "a KDirNotify emission so file managers refresh" what keeps
 *    positional names safe. `announce` below says which directories (ADR 4158).
 */

#include "pdfworker.h"

#include <KDirNotify>
#include <KIO/WorkerFactory>
#include <KPluginFactory>

#include <QCoreApplication>
#include <QDateTime>
#include <QFile>
#include <QFileInfo>
#include <QMimeDatabase>
#include <QMimeType>
#include <QVarLengthArray>

#include <sys/stat.h>

#include <cstdio>
#include <memory>
#include <optional>

namespace
{

/*! How much of a virtual file is handed to KIO at a time. */
constexpr qint64 CHUNK = 512 * 1024;

/*!
 * The restriction level this face opens mounts at, from `PDF_KIO_RESTRICTIONS`.
 *
 * Answers false for a word this build does not know, which is then a refusal rather than a
 * silent OFF: a reader who asked for a level and got the opposite would be worse served than one
 * told their word was not understood. Decision 4 at the top of this file.
 */
bool chosenLevel(uint32_t &level)
{
    const QByteArray word = qgetenv("PDF_KIO_RESTRICTIONS");
    if (word.isEmpty() || word == "off") {
        level = QUORRA_VFS_RESTRICT_OFF;
    } else if (word == "on") {
        level = QUORRA_VFS_RESTRICT_ON;
    } else if (word == "ask") {
        level = QUORRA_VFS_RESTRICT_ASK;
    } else if (word == "warn") {
        level = QUORRA_VFS_RESTRICT_WARN;
    } else {
        return false;
    }
    return true;
}

/*! A refusal's sentence, through the header's two-call idiom. */
QString sentenceOf(const quorra_vfs_refusal *why)
{
    size_t needed = 0;
    if (quorra_vfs_refusal_message(why, nullptr, 0, &needed) != QUORRA_VFS_BUFFER_TOO_SMALL
        || needed == 0) {
        return QStringLiteral("the library would not say why");
    }
    QVarLengthArray<char, 512> room(static_cast<qsizetype>(needed));
    if (quorra_vfs_refusal_message(why, room.data(), needed, &needed) != QUORRA_VFS_OK) {
        return QStringLiteral("the library would not say why");
    }
    return QString::fromUtf8(room.data());
}

/*!
 * The MIME type of a name, by its extension, or an empty string where the extension decides
 * nothing.
 *
 * Every *generated* name in this tree carries a true extension — `.pdf`, `.png`, `.txt`,
 * `.json`, `.xml` — so an extension is the honest answer for them and costs nothing. The two
 * kinds it cannot answer for are a directory and an embedded file the document named without
 * one, and the caller decides what to do about each; answering `application/octet-stream` here
 * would make those two indistinguishable from a file that really is opaque bytes.
 */
QString typeOf(const QString &name)
{
    QMimeDatabase types;
    const QMimeType found = types.mimeTypeForFile(name, QMimeDatabase::MatchExtension);
    return found.isValid() && !found.isDefault() ? found.name() : QString();
}

/*! [`typeOf`] with the fallback a listing wants: opaque bytes rather than nothing. */
QString typeOrBytes(const QString &name)
{
    const QString found = typeOf(name);
    return found.isEmpty() ? QStringLiteral("application/octet-stream") : found;
}

} // namespace

PdfWorker::PdfWorker(const QByteArray &pool, const QByteArray &app)
    : KIO::WorkerBase("pdf", pool, app)
{
    /*
     * The startup check, which is what a C++ caller has in place of a build failure: the header
     * this was compiled against states two numbers, the library answers with two, and a mismatch
     * is refused here rather than acted on. Every operation below fails with that sentence.
     */
    m_agreed = quorra_vfs_abi_check(QUORRA_VFS_ABI_VERSION, QUORRA_VFS_ERRNO_KIND_COUNT) == QUORRA_VFS_OK;
    if (!m_agreed) {
        std::fprintf(stderr,
                     "kio_pdf: this plugin was built against quorra_vfs.h version %u with %u errno "
                     "kind(s), and the library it loaded answers %u and %u\n",
                     QUORRA_VFS_ABI_VERSION, QUORRA_VFS_ERRNO_KIND_COUNT, quorra_vfs_abi_version(),
                     quorra_vfs_errno_kind_count());
    }
}

PdfWorker::~PdfWorker()
{
    quorra_vfs_mount_free(m_mount);
}

bool PdfWorker::locate(const QUrl &url, Located &located, KIO::WorkerResult &why)
{
    if (!m_agreed) {
        why = KIO::WorkerResult::fail(
            KIO::ERR_WORKER_DEFINED,
            QStringLiteral("kio_pdf was built against a different revision of the pdf-vfs ABI "
                           "than the library it loaded; it will not serve anything. Run "
                           "`quorra_vfs_abi_check` to see which number moved."));
        return false;
    }

    const QByteArray path = url.path().toUtf8();
    size_t document = 0;
    if (quorra_vfs_split(path.constData(), &document) != QUORRA_VFS_OK) {
        why = KIO::WorkerResult::fail(KIO::ERR_DOES_NOT_EXIST, url.toDisplayString());
        return false;
    }
    located.document = path.left(static_cast<int>(document));
    located.inside = path.mid(static_cast<int>(document));
    if (located.inside.isEmpty()) {
        located.inside = "/";
    }

    if (m_mount != nullptr && m_document == located.document) {
        return true;
    }
    quorra_vfs_mount_free(m_mount);
    m_mount = nullptr;
    m_document.clear();

    quorra_vfs_refusal *refusal = nullptr;
    /* Decision 4 at the top of this file: the reader's level, from the one channel this face has. */
    uint32_t level = QUORRA_VFS_RESTRICT_OFF;
    if (!chosenLevel(level)) {
        why = KIO::WorkerResult::fail(
            KIO::ERR_WORKER_DEFINED,
            QStringLiteral("PDF_KIO_RESTRICTIONS=%1 is not one of off, on, ask, warn")
                .arg(QString::fromLocal8Bit(qgetenv("PDF_KIO_RESTRICTIONS"))));
        return false;
    }
    if (quorra_vfs_mount_open(located.document.constData(), level, &m_mount, &refusal)
        != QUORRA_VFS_OK) {
        why = refused(refusal, url);
        return false;
    }
    m_document = located.document;
    return true;
}

bool PdfWorker::mayProceed(const Located &located, uint32_t verb, const QUrl &url,
                           KIO::WorkerResult &why)
{
    quorra_vfs_consultation *consultation = nullptr;
    quorra_vfs_refusal *refusal = nullptr;
    if (quorra_vfs_consult(m_mount, located.inside.constData(), verb, &consultation, &refusal)
        != QUORRA_VFS_OK) {
        why = refused(refusal, url);
        return false;
    }
    uint32_t verdict = QUORRA_VFS_VERDICT_PROCEED;
    if (quorra_vfs_consultation_verdict(consultation, &verdict) != QUORRA_VFS_OK) {
        quorra_vfs_consultation_free(consultation);
        why = KIO::WorkerResult::fail(
            KIO::ERR_WORKER_DEFINED,
            QStringLiteral("a consultation that would not say its verdict"));
        return false;
    }
    /*
     * PROCEED, WARN and REFUSE are statements rather than questions, and the verb itself is what
     * acts on them: WARN's sentences arrive as the commit's warnings and REFUSE's as the verb's
     * own refusal, in the core's words. Showing a dialogue for any of the three would be asking
     * a person to decide something already decided.
     */
    if (verdict != QUORRA_VFS_VERDICT_ASK) {
        quorra_vfs_consultation_free(consultation);
        return true;
    }

    size_t needed = 0;
    QString question = QStringLiteral("This document restricts what you asked for. Do it anyway?");
    if (quorra_vfs_consultation_question(consultation, nullptr, 0, &needed) == QUORRA_VFS_BUFFER_TOO_SMALL
        && needed > 0) {
        QVarLengthArray<char, 512> room(static_cast<qsizetype>(needed));
        if (quorra_vfs_consultation_question(consultation, room.data(), needed, &needed) == QUORRA_VFS_OK) {
            question = QString::fromUtf8(room.data());
        }
    }
    quorra_vfs_consultation_free(consultation);

    /* KIO's modal channel, which is what decision 3 reserved it for. */
    const int chose = messageBox(KIO::WorkerBase::QuestionTwoActions, question,
                                 QStringLiteral("Document restriction"),
                                 QStringLiteral("Do it anyway"), QStringLiteral("Cancel"));
    const bool proceed = chose == KIO::WorkerBase::PrimaryAction;

    uint32_t answered = 0;
    refusal = nullptr;
    if (quorra_vfs_answer(m_mount, proceed ? 1u : 0u, &answered, &refusal) != QUORRA_VFS_OK) {
        why = refused(refusal, url);
        return false;
    }
    if (proceed) {
        return true;
    }
    /*
     * A person who declined is not a program that could not ask, so this is ERR_USER_CANCELED
     * rather than the boundary's "a question went unanswered" — which is what the verb would say
     * if it were issued, and would be a sentence about a question they did answer.
     */
    why = KIO::WorkerResult::fail(KIO::ERR_USER_CANCELED, url.toDisplayString());
    return false;
}

KIO::WorkerResult PdfWorker::refused(quorra_vfs_refusal *why, const QUrl &url)
{
    if (why == nullptr) {
        return KIO::WorkerResult::fail(KIO::ERR_WORKER_DEFINED,
                                       QStringLiteral("the tree refused and said nothing, which "
                                                      "is a defect in pdf-vfs-ffi"));
    }
    int32_t code = 0;
    if (quorra_vfs_refusal_errno(why, &code) != QUORRA_VFS_OK) {
        quorra_vfs_refusal_free(why);
        return KIO::WorkerResult::fail(KIO::ERR_WORKER_DEFINED,
                                       QStringLiteral("a refusal that would not say its errno"));
    }
    const QString sentence = sentenceOf(why);
    quorra_vfs_refusal_free(why);

    /* See decision 1 at the top of this file. The four below keep a canned code because KIO's own
     * words for them are true and shorter than ours; everything else carries its reason. */
    switch (code) {
    case 2: /* ENOENT */
        return KIO::WorkerResult::fail(KIO::ERR_DOES_NOT_EXIST, url.toDisplayString());
    case 17: /* EEXIST */
        return KIO::WorkerResult::fail(KIO::ERR_FILE_ALREADY_EXIST, url.toDisplayString());
    case 20: /* ENOTDIR */
        return KIO::WorkerResult::fail(KIO::ERR_IS_FILE, url.toDisplayString());
    case 21: /* EISDIR */
        return KIO::WorkerResult::fail(KIO::ERR_IS_DIRECTORY, url.toDisplayString());
    /* ENOSPC keeps its sentence: KIO's ERR_DISK_FULL would tell a person the disk is full, and
     * what is full is the room this mount gives every write in flight together. */
    case 28: /* ENOSPC */
    default:
        return KIO::WorkerResult::fail(
            KIO::ERR_WORKER_DEFINED,
            QStringLiteral("%1 (%2)").arg(sentence, QString::fromUtf8(quorra_vfs_errno_name(code))));
    }
}

void PdfWorker::speak(quorra_vfs_commit *commit)
{
    size_t count = 0;
    if (commit == nullptr || quorra_vfs_commit_warning_count(commit, &count) != QUORRA_VFS_OK) {
        quorra_vfs_commit_free(commit);
        return;
    }
    for (size_t at = 0; at < count; ++at) {
        size_t needed = 0;
        if (quorra_vfs_commit_warning(commit, at, nullptr, 0, &needed) != QUORRA_VFS_BUFFER_TOO_SMALL) {
            continue;
        }
        QVarLengthArray<char, 512> room(static_cast<qsizetype>(needed));
        if (quorra_vfs_commit_warning(commit, at, room.data(), needed, &needed) == QUORRA_VFS_OK) {
            /* Decision 3 at the top of this file: non-modal, because §7.5.6's note fires on
             * every deletion and a dialogue per `rm` is a face nobody keeps. */
            warning(QString::fromUtf8(room.data()));
        }
    }
    quorra_vfs_commit_free(commit);
}

PdfWorker::Snapshot PdfWorker::directories()
{
    Snapshot found;
    quorra_vfs_listing *listing = nullptr;
    quorra_vfs_refusal *refusal = nullptr;
    if (quorra_vfs_directories(m_mount, &listing, &refusal) != QUORRA_VFS_OK) {
        /* Nothing to announce is the honest answer for a tree that cannot be listed; the verb that
         * follows meets the same refusal and says it. */
        quorra_vfs_refusal_free(refusal);
        return found;
    }
    size_t count = 0;
    if (quorra_vfs_listing_len(listing, &count) == QUORRA_VFS_OK) {
        for (size_t at = 0; at < count; ++at) {
            size_t needed = 0;
            if (quorra_vfs_listing_name(listing, at, nullptr, 0, &needed) != QUORRA_VFS_BUFFER_TOO_SMALL) {
                continue;
            }
            QVarLengthArray<char, 256> room(static_cast<qsizetype>(needed));
            if (quorra_vfs_listing_name(listing, at, room.data(), needed, &needed) == QUORRA_VFS_OK) {
                found << QString::fromUtf8(room.data());
            }
        }
    }
    quorra_vfs_listing_free(listing);
    return found;
}

void PdfWorker::announce(const QUrl &url, const Located &located, const Snapshot &before,
                         bool removed)
{
    /*
     * Decision 6. KIO's change notification is per directory, and a commit renumbers: deleting
     * `0002.pdf` makes the old `0003.pdf` the new `0002.pdf` in pages/, renders/, images/ and
     * text/ at once (RFC 0003 section 5.2, review 2395's F08). So every directory the tree holds
     * after the commit is announced as changed — a file manager re-lists only those it is showing
     * — and every one it held before and not after as removed, which is what takes a view out of
     * `images/0005` once there is no fifth page.
     */
    const Snapshot after = directories();
    const QString document = QString::fromUtf8(located.document);
    const auto urlOf = [&url, &document](const QString &inside) {
        QUrl named(url);
        named.setPath(document + (inside == QLatin1String("/") ? QString() : inside));
        return named;
    };
    QList<QUrl> gone;
    if (removed) {
        gone << url;
    }
    for (const QString &inside : before) {
        if (!after.contains(inside)) {
            gone << urlOf(inside);
        }
    }
    if (!gone.isEmpty()) {
        OrgKdeKDirNotifyInterface::emitFilesRemoved(gone);
    }
    for (const QString &inside : after) {
        OrgKdeKDirNotifyInterface::emitFilesAdded(urlOf(inside));
    }
}

KIO::UDSEntry PdfWorker::entryFor(const QString &name, const QByteArray &inside, bool directory,
                                  std::optional<quint64> size) const
{
    /*
     * The access bits are the CORE's answer rather than a list this file keeps: `quorra_vfs_writable`
     * is the layout table speaking, so what a file manager greys out is the document's own shape —
     * and for a directory it is whether a name in it can be written, which is what paste and
     * delete read the bit as. It generates nothing, so a listing can afford it per entry.
     */
    uint32_t writableBit = 0;
    const bool writable =
        quorra_vfs_writable(m_mount, inside.constData(), &writableBit) == QUORRA_VFS_OK
        && writableBit == 1;

    KIO::UDSEntry entry;
    entry.fastInsert(KIO::UDSEntry::UDS_NAME, name);
    entry.fastInsert(KIO::UDSEntry::UDS_FILE_TYPE, directory ? S_IFDIR : S_IFREG);
    entry.fastInsert(KIO::UDSEntry::UDS_ACCESS,
                     directory ? (writable ? 0755 : 0555) : (writable ? 0644 : 0444));
    if (size.has_value()) {
        entry.fastInsert(KIO::UDSEntry::UDS_SIZE, static_cast<long long>(*size));
    }
    if (!directory) {
        entry.fastInsert(KIO::UDSEntry::UDS_MIME_TYPE, typeOrBytes(name));
    }
    /*
     * Decision 5: every name here is derived from the document, so the document's own time and
     * owner are the honest answer for each — and a commit, which rewrites the file, moves the time,
     * which is how a file manager holding a listing learns that `0003.pdf` is a different page now.
     */
    const QFileInfo document(QString::fromUtf8(m_document));
    if (document.exists()) {
        entry.fastInsert(KIO::UDSEntry::UDS_MODIFICATION_TIME,
                         document.lastModified().toSecsSinceEpoch());
        entry.fastInsert(KIO::UDSEntry::UDS_USER, document.owner());
        entry.fastInsert(KIO::UDSEntry::UDS_GROUP, document.group());
    }
    return entry;
}

KIO::WorkerResult PdfWorker::listDir(const QUrl &url)
{
    Located located;
    KIO::WorkerResult why = KIO::WorkerResult::pass();
    if (!locate(url, located, why)) {
        return why;
    }

    quorra_vfs_listing *listing = nullptr;
    quorra_vfs_refusal *refusal = nullptr;
    if (quorra_vfs_list(m_mount, located.inside.constData(), &listing, &refusal) != QUORRA_VFS_OK) {
        return refused(refusal, url);
    }
    size_t count = 0;
    if (quorra_vfs_listing_len(listing, &count) != QUORRA_VFS_OK) {
        quorra_vfs_listing_free(listing);
        return KIO::WorkerResult::fail(KIO::ERR_WORKER_DEFINED,
                                       QStringLiteral("a listing that would not say its length"));
    }
    for (size_t at = 0; at < count; ++at) {
        size_t needed = 0;
        uint32_t kind = QUORRA_VFS_KIND_FILE;
        if (quorra_vfs_listing_name(listing, at, nullptr, 0, &needed) != QUORRA_VFS_BUFFER_TOO_SMALL) {
            continue;
        }
        QVarLengthArray<char, 256> room(static_cast<qsizetype>(needed));
        if (quorra_vfs_listing_name(listing, at, room.data(), needed, &needed) != QUORRA_VFS_OK
            || quorra_vfs_listing_kind(listing, at, &kind) != QUORRA_VFS_OK) {
            continue;
        }
        const QString name = QString::fromUtf8(room.data());
        QByteArray inside = located.inside;
        if (!inside.endsWith('/')) {
            inside += '/';
        }
        inside += room.data();
        /* Decision 2: no size here. A listing that stated one would generate every file. */
        listEntry(entryFor(name, inside, kind == QUORRA_VFS_KIND_DIRECTORY, std::nullopt));
    }
    quorra_vfs_listing_free(listing);
    return KIO::WorkerResult::pass();
}

KIO::WorkerResult PdfWorker::stat(const QUrl &url)
{
    Located located;
    KIO::WorkerResult why = KIO::WorkerResult::pass();
    if (!locate(url, located, why)) {
        return why;
    }

    quorra_vfs_attributes attributes;
    quorra_vfs_refusal *refusal = nullptr;
    if (quorra_vfs_stat(m_mount, located.inside.constData(), &attributes, &refusal) != QUORRA_VFS_OK) {
        return refused(refusal, url);
    }
    const QString name = QString::fromUtf8(located.inside).section(QLatin1Char('/'), -1);
    statEntry(entryFor(name.isEmpty() ? QStringLiteral(".") : name, located.inside,
                       attributes.kind == QUORRA_VFS_KIND_DIRECTORY,
                       attributes.has_size != 0 ? std::optional<quint64>(attributes.size)
                                                : std::nullopt));
    return KIO::WorkerResult::pass();
}

KIO::WorkerResult PdfWorker::mimetype(const QUrl &url)
{
    /*
     * Answered from the name rather than by reading the file. The alternative KIO offers is worse
     * than it looks: a worker that does not implement this has a whole `get` issued instead, so
     * hovering over a 300 dpi render would rasterise it.
     */
    Located located;
    KIO::WorkerResult why = KIO::WorkerResult::pass();
    if (!locate(url, located, why)) {
        return why;
    }
    const QString name = QString::fromUtf8(located.inside).section(QLatin1Char('/'), -1);
    const QString byName = typeOf(name);
    if (!byName.isEmpty()) {
        mimeType(byName);
        return KIO::WorkerResult::pass();
    }

    /*
     * The extension decided nothing, so the *core* is asked. That is a directory — `pages`,
     * `renders`, `150dpi` — or an embedded file the document named without an extension, and
     * telling a file manager that `pages/` is opaque bytes would stop it entering the directory
     * at all. A `stat` of a directory generates nothing (its size is not a number), so this is
     * free for the case it exists for; for the extension-less attachment it costs the generation
     * a `get` would have cost anyway, and the core's cache keeps it.
     */
    quorra_vfs_attributes attributes;
    quorra_vfs_refusal *refusal = nullptr;
    if (quorra_vfs_stat(m_mount, located.inside.constData(), &attributes, &refusal) != QUORRA_VFS_OK) {
        return refused(refusal, url);
    }
    mimeType(attributes.kind == QUORRA_VFS_KIND_DIRECTORY
                 ? QStringLiteral("inode/directory")
                 : QStringLiteral("application/octet-stream"));
    return KIO::WorkerResult::pass();
}

KIO::WorkerResult PdfWorker::get(const QUrl &url)
{
    Located located;
    KIO::WorkerResult why = KIO::WorkerResult::pass();
    if (!locate(url, located, why)) {
        return why;
    }

    if (!mayProceed(located, QUORRA_VFS_VERB_READ, url, why)) {
        return why;
    }

    quorra_vfs_file *file = nullptr;
    quorra_vfs_refusal *refusal = nullptr;
    if (quorra_vfs_open(m_mount, located.inside.constData(), &file, &refusal) != QUORRA_VFS_OK) {
        return refused(refusal, url);
    }
    uint64_t size = 0;
    if (quorra_vfs_file_size(file, &size) != QUORRA_VFS_OK) {
        quorra_vfs_file_free(file);
        return KIO::WorkerResult::fail(KIO::ERR_WORKER_DEFINED,
                                       QStringLiteral("an open file that would not say its size"));
    }
    const QString name = QString::fromUtf8(located.inside).section(QLatin1Char('/'), -1);
    mimeType(typeOrBytes(name));
    totalSize(size);

    QByteArray chunk;
    uint64_t at = 0;
    while (at < size) {
        const qint64 wanted = qMin<qint64>(CHUNK, static_cast<qint64>(size - at));
        chunk.resize(wanted);
        size_t filled = 0;
        if (quorra_vfs_file_read(file, at, reinterpret_cast<uint8_t *>(chunk.data()),
                             static_cast<size_t>(wanted), &filled)
                != QUORRA_VFS_OK
            || filled == 0) {
            quorra_vfs_file_free(file);
            return KIO::WorkerResult::fail(KIO::ERR_CANNOT_READ, url.toDisplayString());
        }
        chunk.resize(static_cast<qsizetype>(filled));
        data(chunk);
        at += filled;
        processedSize(at);
    }
    quorra_vfs_file_free(file);
    /* An empty block is how KIO is told the data has ended. */
    data(QByteArray());
    return KIO::WorkerResult::pass();
}

KIO::WorkerResult PdfWorker::put(const QUrl &url, int permissions, KIO::JobFlags flags)
{
    Q_UNUSED(permissions)

    Located located;
    KIO::WorkerResult why = KIO::WorkerResult::pass();
    if (!locate(url, located, why)) {
        return why;
    }

    /*
     * Asked before a byte is read off the socket, so that a person declining is not first made to
     * wait for a file they are about to refuse to write.
     */
    if (!mayProceed(located, QUORRA_VFS_VERB_WRITE, url, why)) {
        return why;
    }

    /*
     * RFC 0003 section 5.4's commit point for this face is still the end of the `put` — "a KIO
     * `put` commits when the worker's `put` completes (KIO's verb is already transactional)" —
     * but the bytes go into the mount as they arrive rather than into a buffer here (ADR 4156):
     * the core refuses the block that would pass its ceiling, so an upload too large for the
     * mount is refused by name after the ceiling and one block, never after the whole stream.
     *
     * KIO's Overwrite flag is the core's `replace` (ADR 4155): without it an existing name is
     * ERR_FILE_ALREADY_EXIST, which is what makes a file manager ask; with it, the core replaces
     * — a page by the copied document's pages (ADR 4233) — and refuses by name where the tree has
     * no verb that replaces the name.
     */
    quorra_vfs_refusal *refusal = nullptr;
    uint64_t token = 0;
    const bool overwrite = flags.testFlag(KIO::Overwrite);
    if (overwrite) {
        sayWhatAnOverwriteDoes(located);
    }
    if (quorra_vfs_create(m_mount, located.inside.constData(), overwrite ? 1u : 0u, &token,
                          &refusal)
        != QUORRA_VFS_OK) {
        /*
         * The name exists, and KIO's canned "already exists" is what makes a file manager ask
         * "replace?": the job is told first what saying yes would stage (ADR 4241, ADR 4253).
         */
        int32_t code = 0;
        if (!overwrite && refusal != nullptr
            && quorra_vfs_refusal_errno(refusal, &code) == QUORRA_VFS_OK && code == 17 /* EEXIST */) {
            sayWhatAnOverwriteDoes(located);
        }
        return refused(refusal, url);
    }
    const Snapshot before = directories();

    QByteArray chunk;
    uint64_t at = 0;
    int read = 0;
    do {
        dataReq();
        read = readData(chunk);
        if (read > 0) {
            refusal = nullptr;
            if (quorra_vfs_write_at(m_mount, token, at,
                                    reinterpret_cast<const uint8_t *>(chunk.constData()),
                                    static_cast<size_t>(chunk.size()), &refusal)
                != QUORRA_VFS_OK) {
                quorra_vfs_release(m_mount, token);
                return refused(refusal, url);
            }
            at += static_cast<uint64_t>(chunk.size());
        }
    } while (read > 0);
    if (read < 0) {
        quorra_vfs_release(m_mount, token);
        return KIO::WorkerResult::fail(KIO::ERR_CANNOT_READ, url.toDisplayString());
    }

    quorra_vfs_commit *commit = nullptr;
    refusal = nullptr;
    const int32_t flushed = quorra_vfs_flush(m_mount, token, &commit, &refusal);
    quorra_vfs_release(m_mount, token);
    if (flushed != QUORRA_VFS_OK) {
        return refused(refusal, url);
    }
    speak(commit);
    announce(url, located, before, false);
    return KIO::WorkerResult::pass();
}

void PdfWorker::sayWhatAnOverwriteDoes(const Located &located)
{
    uint32_t meaning = QUORRA_VFS_MEANS_NOTHING;
    quorra_vfs_refusal *refusal = nullptr;
    if (quorra_vfs_overwrite_meaning(m_mount, located.inside.constData(), &meaning, &refusal)
        != QUORRA_VFS_OK) {
        /* The create that follows, or followed, gives this refusal itself, by name. */
        quorra_vfs_refusal_free(refusal);
        return;
    }
    const QString name = QString::fromUtf8(located.inside);
    QString does;
    switch (meaning) {
    case QUORRA_VFS_MEANS_REPLACE_PAGE:
        does = QStringLiteral("puts every page of the copied document in this page's place, "
                              "as one update appended to the file");
        break;
    case QUORRA_VFS_MEANS_INSERT_PAGES:
        does = QStringLiteral("inserts every page of the copied document at this position");
        break;
    case QUORRA_VFS_MEANS_EMBED_FILE:
        does = QStringLiteral("embeds the copied file under this name");
        break;
    case QUORRA_VFS_MEANS_SET_INFORMATION:
        does = QStringLiteral("sets the document's information from the copied JSON");
        break;
    default:
        return;
    }
    infoMessage(QStringLiteral("Writing over %1 %2.").arg(name, does));
}

KIO::WorkerResult PdfWorker::del(const QUrl &url, bool isfile)
{
    Q_UNUSED(isfile)

    Located located;
    KIO::WorkerResult why = KIO::WorkerResult::pass();
    if (!locate(url, located, why)) {
        return why;
    }
    if (!mayProceed(located, QUORRA_VFS_VERB_DELETE, url, why)) {
        return why;
    }
    const Snapshot before = directories();
    quorra_vfs_commit *commit = nullptr;
    quorra_vfs_refusal *refusal = nullptr;
    if (quorra_vfs_remove(m_mount, located.inside.constData(), &commit, &refusal) != QUORRA_VFS_OK) {
        return refused(refusal, url);
    }
    speak(commit);
    announce(url, located, before, true);
    return KIO::WorkerResult::pass();
}

KIO::WorkerResult PdfWorker::mkdir(const QUrl &url, int permissions)
{
    Q_UNUSED(permissions)

    Located located;
    KIO::WorkerResult why = KIO::WorkerResult::pass();
    if (!locate(url, located, why)) {
        return why;
    }
    quorra_vfs_refusal *refusal = nullptr;
    quorra_vfs_create_directory(m_mount, located.inside.constData(), &refusal);
    return refused(refusal, url);
}

KIO::WorkerResult PdfWorker::rename(const QUrl &src, const QUrl &dest, KIO::JobFlags flags)
{
    Q_UNUSED(flags)

    Located from;
    KIO::WorkerResult why = KIO::WorkerResult::pass();
    if (!locate(src, from, why)) {
        return why;
    }
    /* A rename out of this tree is a copy and a delete, which KIO does for us; a rename *within*
     * it is what section 5.3 refuses, and the core is asked either way so the sentence is one.
     * Where the destination is inside a document too, its own inside path is what the sentence
     * names — a `mv 0007 0002` should read as the two ordinals it is. */
    QByteArray target = dest.path().toUtf8();
    size_t document = 0;
    if (quorra_vfs_split(target.constData(), &document) == QUORRA_VFS_OK) {
        target = target.mid(static_cast<int>(document));
        if (target.isEmpty()) {
            target = "/";
        }
    }
    quorra_vfs_refusal *refusal = nullptr;
    quorra_vfs_rename(m_mount, from.inside.constData(), target.constData(), &refusal);
    return refused(refusal, src);
}

KIO::WorkerResult PdfWorker::symlink(const QString &target, const QUrl &dest, KIO::JobFlags flags)
{
    Q_UNUSED(target)
    Q_UNUSED(flags)
    Q_UNUSED(dest)
    /* The layout has no symbolic links and inventing one would be a name that is not the
     * document's. Stated rather than inherited: `WorkerBase`'s own default is ERR_UNSUPPORTED_ACTION
     * with no reason at all. */
    return KIO::WorkerResult::fail(
        KIO::ERR_WORKER_DEFINED,
        QStringLiteral("this tree has no symbolic links: every name in it is a position in the "
                       "document, and a link would name something the file does not say"));
}

KIO::WorkerResult PdfWorker::chmod(const QUrl &url, int permissions)
{
    Q_UNUSED(url)
    Q_UNUSED(permissions)
    return KIO::WorkerResult::fail(
        KIO::ERR_WORKER_DEFINED,
        QStringLiteral("the access bits in this tree are the document's own shape — what a write "
                       "to a name would mean — and are not a property anyone can set"));
}

/*
 * The two entry points KIO uses. `kioworker` loads this module with QPluginLoader and resolves
 * `kdemain`; the plugin metadata beside it is what `KProtocolInfo` reads to know that `pdf:` is
 * served here at all, and it is embedded by the factory macro below.
 */
class PdfWorkerFactory : public KIO::WorkerFactory
{
    Q_OBJECT
public:
    explicit PdfWorkerFactory(QObject *parent = nullptr)
        : KIO::WorkerFactory(parent)
    {
    }

    std::unique_ptr<KIO::WorkerBase> createWorker(const QByteArray &pool,
                                                  const QByteArray &app) override
    {
        return std::make_unique<PdfWorker>(pool, app);
    }
};

K_PLUGIN_CLASS_WITH_JSON(PdfWorkerFactory, "pdf.json")

extern "C" int Q_DECL_EXPORT kdemain(int argc, char **argv)
{
    QCoreApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("kio_pdf"));

    if (argc != 4) {
        std::fprintf(stderr, "Usage: kio_pdf protocol domain-socket1 domain-socket2\n");
        return -1;
    }

    PdfWorker worker(argv[2], argv[3]);
    worker.dispatchLoop();
    return 0;
}

#include "pdfworker.moc"
