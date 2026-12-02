/*
 * drive_the_worker.cpp — the plugin, driven through real KIO, with no KDE session.
 *
 * WHY THIS EXISTS. Every other instrument in this round tests something *beside* the worker: the
 * Rust tests test the core, the C driver tests the ABI, and the header check tests the two
 * against each other. None of them loads `pdf.so`, and none of them makes KIO fork `kioworker`,
 * read the plugin's metadata, decide that `pdf:` is served here, and send it a command over a
 * socket. This program does exactly that — it is a KIO *client*, running the same jobs Dolphin
 * runs — so what it exercises is the real plugin through the real protocol.
 *
 * WHAT IT IS NOT. It is not Dolphin. It says nothing about how a file manager renders a listing,
 * about the `archiveMimetype` association that makes a click on a PDF enter it as a folder, or
 * about anything a person sees. Those need a session; this needs a QCoreApplication.
 *
 * Usage: drive_the_worker <document.pdf> <scratch-copy.pdf>
 * with QT_PLUGIN_PATH naming a directory whose kf6/kio/ holds pdf.so.
 */

#include <KDirNotify>
#include <KIO/DeleteJob>
#include <KIO/Job>
#include <KIO/TransferJob>
#include <KIO/ListJob>
#include <KIO/MkdirJob>
#include <KIO/SimpleJob>
#include <KIO/StatJob>
#include <KIO/StoredTransferJob>

#include <QCoreApplication>
#include <QDBusConnection>
#include <QElapsedTimer>
#include <QEventLoop>
#include <QStringList>
#include <QTextStream>
#include <QUrl>

namespace
{

QTextStream &out()
{
    static QTextStream stream(stdout);
    return stream;
}

/*! `pdf:` plus a document's path plus a path inside it. */
QUrl at(const QString &document, const QString &inside)
{
    QUrl url;
    url.setScheme(QStringLiteral("pdf"));
    url.setPath(document + inside);
    return url;
}

/*!
 * Every name a `listDir` produced, in the order the worker sent them.
 *
 * The "." KIO puts at the end of every listing is dropped here. It is **KIO's own** and not the
 * worker's — `quorra_vfs_list` never answers it, and the worker sends exactly what the core says —
 * so counting it would make every number here one larger than the document's.
 */
QStringList listing(const QUrl &url, QString &why)
{
    QStringList names;
    KIO::ListJob *job = KIO::listDir(url, KIO::HideProgressInfo);
    QObject::connect(job, &KIO::ListJob::entries, job,
                     [&names](KIO::Job *, const KIO::UDSEntryList &entries) {
                         for (const KIO::UDSEntry &entry : entries) {
                             const QString name = entry.stringValue(KIO::UDSEntry::UDS_NAME);
                             if (name != QLatin1String(".")) {
                                 names << name;
                             }
                         }
                     });
    if (!job->exec()) {
        why = job->errorString();
    }
    return names;
}

/*! The entry a `listDir` of `url` produced for `name`, or an empty one. */
KIO::UDSEntry listedEntry(const QUrl &url, const QString &name)
{
    KIO::UDSEntry found;
    KIO::ListJob *job = KIO::listDir(url, KIO::HideProgressInfo);
    QObject::connect(job, &KIO::ListJob::entries, job,
                     [&found, &name](KIO::Job *, const KIO::UDSEntryList &entries) {
                         for (const KIO::UDSEntry &entry : entries) {
                             if (entry.stringValue(KIO::UDSEntry::UDS_NAME) == name) {
                                 found = entry;
                             }
                         }
                     });
    job->exec();
    return found;
}

/*!
 * What KDirNotify said about one document, as paths inside it, while a job ran.
 *
 * The worker is a separate process and its only channel to a file manager is the session bus, so
 * this listens there exactly as `KDirLister` does — on every service and every object path.
 */
struct Heard {
    QStringList added;
    QStringList removed;
};

class Listener
{
public:
    explicit Listener(const QString &document)
        : m_interface(QString(), QString(), QDBusConnection::sessionBus())
        , m_document(document)
    {
        QObject::connect(&m_interface, &OrgKdeKDirNotifyInterface::FilesAdded, &m_interface,
                         [this](const QString &directory) { note(m_heard.added, directory); });
        QObject::connect(&m_interface, &OrgKdeKDirNotifyInterface::FilesRemoved, &m_interface,
                         [this](const QStringList &files) {
                             for (const QString &file : files) {
                                 note(m_heard.removed, file);
                             }
                         });
    }

    /*!
     * Waits until every one of `expected` has been announced as added, then answers what was
     * heard and forgets it.
     *
     * The worker emits a commit's announcements in one burst on one bus connection, and D-Bus
     * delivers one sender's signals in order, so waiting for the *last* directory it announces
     * (`/meta`, the root's last entry) means the whole burst is here and nothing of it can spill
     * into the next operation's count. The thirty seconds are a bound on a failure, not a pause:
     * the loop leaves the moment the condition holds.
     */
    Heard take(const QStringList &expected)
    {
        QElapsedTimer waited;
        waited.start();
        const auto complete = [this, &expected] {
            for (const QString &one : expected) {
                if (!m_heard.added.contains(one)) {
                    return false;
                }
            }
            return true;
        };
        while (!complete() && waited.elapsed() < 30000) {
            QCoreApplication::processEvents(QEventLoop::AllEvents, 50);
        }
        Heard heard = m_heard;
        m_heard = Heard();
        heard.added.sort();
        heard.removed.sort();
        return heard;
    }

    /*! Forgets anything heard so far, so that only the next operation's announcements count. */
    void reset()
    {
        QCoreApplication::processEvents(QEventLoop::AllEvents);
        m_heard = Heard();
    }

private:
    void note(QStringList &into, const QString &said)
    {
        const QString path = QUrl(said).path();
        if (path.startsWith(m_document)) {
            const QString inside = path.mid(m_document.size());
            into << (inside.isEmpty() ? QStringLiteral("/") : inside);
        }
    }

    OrgKdeKDirNotifyInterface m_interface;
    QString m_document;
    Heard m_heard;
};

/*! The number of pages a listing of pages/ shows. */
qsizetype pageCount(const QString &document)
{
    QString why;
    return listing(at(document, QStringLiteral("/pages")), why).size();
}

} // namespace

int main(int argc, char **argv)
{
    QCoreApplication app(argc, argv);
    if (argc != 3) {
        out() << "usage: drive_the_worker <document.pdf> <scratch-copy.pdf>\n";
        return 2;
    }
    const QString document = QString::fromLocal8Bit(argv[1]);
    const QString scratch = QString::fromLocal8Bit(argv[2]);

    /* 1. The root of the tree, which RFC 0003 section 4 says has six directories in it. */
    QString why;
    QStringList root = listing(at(document, QString()), why);
    if (!why.isEmpty()) {
        out() << "root refused: " << why << "\n";
        out().flush();
        return 1;
    }
    out() << "root: " << root.join(QLatin1Char(' ')) << "\n";

    /* 1a. Review 2395's F14: a listing and a stat describe one name one way, with a time. */
    const KIO::UDSEntry listedPages = listedEntry(at(document, QString()), QStringLiteral("pages"));
    KIO::StatJob *statPages = KIO::stat(at(document, QStringLiteral("/pages")), KIO::HideProgressInfo);
    statPages->exec();
    const KIO::UDSEntry stattedPages = statPages->statResult();
    out() << "pages access: listed " << QString::number(listedPages.numberValue(KIO::UDSEntry::UDS_ACCESS, -1), 8)
          << " statted " << QString::number(stattedPages.numberValue(KIO::UDSEntry::UDS_ACCESS, -1), 8)
          << ", timed " << (listedPages.contains(KIO::UDSEntry::UDS_MODIFICATION_TIME) ? 1 : 0) << " "
          << (stattedPages.contains(KIO::UDSEntry::UDS_MODIFICATION_TIME) ? 1 : 0) << "\n";

    /* 2. One page per page. */
    QStringList pages = listing(at(document, QStringLiteral("/pages")), why);
    if (!why.isEmpty()) {
        out() << "pages refused: " << why << "\n";
        out().flush();
        return 1;
    }
    out() << "pages: " << pages.join(QLatin1Char(' ')) << "\n";

    /* 3. A stat, whose size RFC 0003 section 5.5 requires to be the file's own. */
    const QUrl first = at(document, QStringLiteral("/pages/0001.pdf"));
    KIO::StatJob *stat = KIO::stat(first, KIO::HideProgressInfo);
    if (!stat->exec()) {
        out() << "stat refused: " << stat->errorString() << "\n";
        out().flush();
        return 1;
    }
    const KIO::UDSEntry found = stat->statResult();
    const qint64 stated = found.numberValue(KIO::UDSEntry::UDS_SIZE, -1);
    out() << "stat: " << found.stringValue(KIO::UDSEntry::UDS_NAME) << ", directory "
          << (found.isDir() ? 1 : 0) << ", " << stated << " byte(s), type "
          << found.stringValue(KIO::UDSEntry::UDS_MIME_TYPE) << "\n";

    /* 4. And a get, whose bytes are the same length the stat stated. `cp` IS page extraction. */
    KIO::StoredTransferJob *got = KIO::storedGet(first, KIO::NoReload, KIO::HideProgressInfo);
    if (!got->exec()) {
        out() << "get refused: " << got->errorString() << "\n";
        out().flush();
        return 1;
    }
    const QByteArray page = got->data();
    out() << "get: " << page.size() << " byte(s), beginning " << QString::fromLatin1(page.left(5))
          << ", agreeing with the stat " << (page.size() == stated ? 1 : 0) << "\n";

    /* 5-7. Section 5.3's refusals, each reaching a person as its own sentence. */
    KIO::SimpleJob *made = KIO::mkdir(at(document, QStringLiteral("/fonts")));
    made->exec();
    out() << "mkdir: " << made->errorString() << "\n";

    KIO::SimpleJob *moved = KIO::rename(first, at(document, QStringLiteral("/pages/0002.pdf")),
                                        KIO::Overwrite);
    moved->exec();
    out() << "rename: " << moved->errorString() << "\n";

    KIO::StoredTransferJob *typed =
        KIO::storedPut(QByteArray("nothing"), at(document, QStringLiteral("/text/0001.txt")), -1,
                       KIO::Overwrite | KIO::HideProgressInfo);
    typed->exec();
    out() << "put into text/: " << typed->errorString() << "\n";

    /* 8-11. Section 5.2's verbs, over the scratch copy, through KIO's own put and del. */
    const bool bus = QDBusConnection::sessionBus().isConnected();
    out() << "session bus: " << (bus ? 1 : 0) << "\n";
    Listener listener(scratch);
    /* What every commit below must announce, ending with the last directory the worker names. */
    const auto heard = [&listener, bus](const char *after, const QStringList &expected) {
        if (!bus) {
            return;
        }
        const Heard said = listener.take(expected + QStringList{QStringLiteral("/meta")});
        out() << "notified after the " << after << ": added " << said.added.join(QLatin1Char(' '))
              << "; removed " << said.removed.join(QLatin1Char(' ')) << "\n";
    };

    listener.reset();
    KIO::SimpleJob *deleted =
        KIO::file_delete(at(scratch, QStringLiteral("/pages/0005.pdf")), KIO::HideProgressInfo);
    /*
     * `CLAUDE.md` principle 3's *warn* channel, end to end. A deletion always produces one —
     * §7.5.6 leaves the deleted object's bytes in the file — and the worker sends it with KIO's
     * non-modal `warning()`, which arrives here as `KJob::warning`. Printing it is what makes
     * this a demonstration that the channel exists rather than a claim that it does.
     */
    QObject::connect(deleted, &KJob::warning, deleted, [](KJob *, const QString &said) {
        out() << "the document said: " << said.left(60) << "\n";
    });
    if (!deleted->exec()) {
        out() << "delete refused: " << deleted->errorString() << "\n";
        out().flush();
        return 1;
    }
    out() << "after the delete: " << pageCount(scratch) << " page(s)\n";
    heard("delete", {QStringLiteral("/"), QStringLiteral("/pages"), QStringLiteral("/images"),
                     QStringLiteral("/text"), QStringLiteral("/images/0004")});

    /*
     * Review 2395's F15: a put onto a page that exists. Without KIO's Overwrite flag it is
     * ERR_FILE_ALREADY_EXIST, which is what makes a file manager ask; with it, the page is
     * replaced by the copied document's pages (A1532, ADR 4233) — one page here, so the count
     * stays where an insertion would have raised it. Both jobs are told what the overwrite
     * stages, in the core's answer to `quorra_vfs_overwrite_meaning` (ADR 4241, ADR 4253): the
     * first so that the question a file manager asks next can be answered knowingly.
     */
    const auto told = [](KJob *job, const QString &which) {
        QObject::connect(job, &KJob::infoMessage, job, [which](KJob *, const QString &said) {
            out() << "the job " << which << " was told: " << said << "\n";
        });
    };
    KIO::StoredTransferJob *onto =
        KIO::storedPut(page, at(scratch, QStringLiteral("/pages/0002.pdf")), -1, KIO::HideProgressInfo);
    told(onto, QStringLiteral("without overwrite"));
    onto->exec();
    out() << "put onto 0002 without overwrite: already exists "
          << (onto->error() == KIO::ERR_FILE_ALREADY_EXIST ? 1 : 0) << "\n";
    KIO::StoredTransferJob *over =
        KIO::storedPut(page, at(scratch, QStringLiteral("/pages/0002.pdf")), -1,
                       KIO::Overwrite | KIO::HideProgressInfo);
    told(over, QStringLiteral("with overwrite"));
    over->exec();
    out() << "put onto 0002 with overwrite: "
          << (over->error() == 0 ? QStringLiteral("replaced") : over->errorString()) << "\n";
    out() << "after the overwrites: " << pageCount(scratch) << " page(s)\n";

    /* An insertion is a copy to the name one past the last page, which is a new name. */
    listener.reset();
    KIO::StoredTransferJob *inserted =
        KIO::storedPut(page, at(scratch, QStringLiteral("/pages/0005.pdf")), -1, KIO::HideProgressInfo);
    if (!inserted->exec()) {
        out() << "insert refused: " << inserted->errorString() << "\n";
        out().flush();
        return 1;
    }
    out() << "after the insert: " << pageCount(scratch) << " page(s)\n";
    heard("insert", {QStringLiteral("/pages"), QStringLiteral("/images/0005")});

    /*
     * Review 2395's F09: an upload larger than the mount lets one write hold, offered a mebibyte
     * at a time. The worker refuses it at the block that passes the ceiling, so how much of it was
     * ever asked for is the measure — the whole stream, before, because the worker kept it all.
     */
    constexpr qint64 mebibyte = 1024 * 1024;
    constexpr qint64 offered = 600;
    qint64 supplied = 0;
    KIO::TransferJob *large =
        KIO::put(at(scratch, QStringLiteral("/attachments/large.bin")), -1, KIO::HideProgressInfo);
    QObject::connect(large, &KIO::TransferJob::dataReq, large,
                     [&supplied](KIO::Job *, QByteArray &data) {
                         if (supplied < offered) {
                             data = QByteArray(mebibyte, 'x');
                             ++supplied;
                         } else {
                             data.clear();
                         }
                     });
    large->exec();
    out() << "too large: supplied " << supplied << " MiB of " << offered << ", "
          << large->errorString() << "\n";

    out() << "ok\n";
    out().flush();
    return 0;
}
