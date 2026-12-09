/* One document's print job driven through quorra_print_* (RFC 0017 section 4.1, ADR 4586):
 * settings, prepare, the losses read as an owned batch, the one question answered, and the
 * package handed over. Given a PRINTER, the Windows half spools PAGE to that queue silently and
 * waits for the job (ADR 4617); CI reads what the queue printed back against PAGE. Without one,
 * the same job finds no queue, which is status 7 on every system but Windows.
 *
 *   print_a_job STAMP.pdf PAGE.pdf OUT.xps [PRINTER]
 *
 * STAMP is a page whose stamp annotation does not print (one loss), PAGE a page with none. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "quorra.h"

static unsigned char *read_file(const char *path, size_t *len) {
    FILE *file = fopen(path, "rb");
    if (!file) {
        return NULL;
    }
    fseek(file, 0, SEEK_END);
    long size = ftell(file);
    fseek(file, 0, SEEK_SET);
    unsigned char *bytes = malloc(size > 0 ? (size_t)size : 1);
    *len = bytes ? fread(bytes, 1, (size_t)size, file) : 0;
    fclose(file);
    return bytes;
}

/* A string read in the two-call idiom; the caller frees it. */
static char *report_of(const quorra_print_job *job) {
    size_t needed = 0;
    quorra_print_job_report(job, NULL, 0, &needed);
    char *text = malloc(needed);
    if (text && quorra_print_job_report(job, text, needed, &needed) != QUORRA_OK) {
        text[0] = '\0';
    }
    return text;
}

static quorra_print_job *opened(const unsigned char *bytes, size_t len, const char *name) {
    quorra_print_job *job = NULL;
    if (quorra_print_job_open(bytes, len, name, NULL, &job) != QUORRA_OK) {
        fprintf(stderr, "quorra_print_job_open refused its arguments\n");
        exit(1);
    }
    quorra_print_job_set_package_only(job, true);
    return job;
}

/* Every entry of the job's batch, read after the job is freed: the batch is the caller's. */
static void say_losses(const char *who, quorra_print_job *job) {
    quorra_print_loss_batch *losses = NULL;
    quorra_print_losses(job, &losses);
    quorra_print_job_free(job);
    size_t count = 0;
    quorra_print_losses_count(losses, &count);
    printf("%s: %zu finding(s)\n", who, count);
    for (size_t index = 0; index < count; index++) {
        uint32_t kind = 99;
        size_t page = 0;
        char sentence[1024];
        size_t needed = 0;
        quorra_print_losses_kind(losses, index, &kind);
        int32_t paged = quorra_print_losses_page(losses, index, &page);
        quorra_print_losses_sentence(losses, index, sentence, sizeof sentence, &needed);
        printf("  kind %u, page %s%zu: %s\n", kind, paged == QUORRA_OK ? "" : "none ",
               paged == QUORRA_OK ? page : 0, sentence);
    }
    size_t page = 0;
    printf("%s: past the batch %d\n", who, quorra_print_losses_page(losses, count, &page));
    quorra_print_losses_free(losses);
}

int main(int argc, char **argv) {
    if (argc != 4 && argc != 5) {
        fprintf(stderr, "usage: print_a_job STAMP.pdf PAGE.pdf OUT.xps [PRINTER]\n");
        return 2;
    }
    size_t stamp_len = 0, page_len = 0;
    unsigned char *stamp = read_file(argv[1], &stamp_len);
    unsigned char *page = read_file(argv[2], &page_len);
    if (!stamp || !page) {
        fprintf(stderr, "the fixtures do not read\n");
        return 1;
    }
    int32_t exit_status = -1;
    uint32_t stage = 99;

    /* Where the document is read (ADR 5254): the default job, a job in this process, and a job
     * whose worker is not there, which stops at QUORRA_PRINT_UNOPENED. */
    {
        char line[2048];
        size_t said = 0;
        quorra_print_job *job = NULL;
        quorra_print_job_open(page, page_len, "page.pdf", NULL, &job);
        quorra_print_job_confinement(job, line, sizeof line, &said);
        printf("default confinement: %s\n", line);
        quorra_print_job_free(job);
        quorra_print_job_open_in(page, page_len, "page.pdf", NULL, NULL, &job);
        quorra_print_job_confinement(job, line, sizeof line, &said);
        printf("in this process: %s\n", line);
        quorra_print_job_free(job);
        quorra_print_job_open_in(page, page_len, "page.pdf", NULL, "no-such-print-worker", &job);
        quorra_print_job_prepare(job, &exit_status);
        quorra_print_job_progress(job, &stage);
        printf("no worker: exit %d, stage %u\n", exit_status, stage);
        quorra_print_job_free(job);
    }

    /* A silent job with no level refuses the loss: status 5, the loss in the batch, no package. */
    quorra_print_job *silent = opened(stamp, stamp_len, "stamp.pdf");
    quorra_print_job_prepare(silent, &exit_status);
    quorra_print_job_progress(silent, &stage);
    size_t needed = 0;
    int32_t package = quorra_print_job_package(silent, NULL, 0, &needed);
    printf("silent: exit %d, stage %u, package %d\n", exit_status, stage, package);
    say_losses("silent", silent);

    /* An interactive job is asked once; a yes prints past the loss with status 1. */
    quorra_print_job *asked = opened(stamp, stamp_len, "stamp.pdf");
    quorra_print_job_set_interactive(asked, true);
    quorra_print_job_prepare(asked, &exit_status);
    quorra_print_job_progress(asked, &stage);
    char question[512];
    quorra_print_job_question(asked, question, sizeof question, &needed);
    printf("asked: exit %d, stage %u, question: %s\n", exit_status, stage, question);
    quorra_print_job_answer(asked, true, &exit_status);
    printf("answered: exit %d\n", exit_status);
    quorra_print_job_deliver(asked, &exit_status);
    quorra_print_job_progress(asked, &stage);
    quorra_print_job_package(asked, NULL, 0, &needed);
    unsigned char *bytes = malloc(needed);
    if (!bytes || quorra_print_job_package(asked, bytes, needed, &needed) != QUORRA_OK) {
        fprintf(stderr, "the package was not handed over\n");
        return 1;
    }
    FILE *out = fopen(argv[3], "wb");
    if (!out || fwrite(bytes, 1, needed, out) != needed) {
        fprintf(stderr, "the package was not written\n");
        return 1;
    }
    fclose(out);
    free(bytes);
    printf("delivered: exit %d, stage %u, package %zu bytes, starts %s\n", exit_status, stage,
           needed, needed > 2 ? "PK" : "short");
    say_losses("asked", asked);

    /* A clean page under every setting, run in one call: status 0, the settings in the report. */
    quorra_print_job *clean = opened(page, page_len, "page.pdf");
    int32_t refusals[7] = {
        quorra_print_job_set_pages(clean, "0"),
        quorra_print_job_set_dpi(clean, 10.0f),
        quorra_print_job_set_duplex(clean, 9u),
        quorra_print_job_set_scale(clean, "larger"),
        quorra_print_job_set_n_up(clean, 3u),
        quorra_print_job_set_collate(clean, "sometimes"),
        quorra_print_job_set_tray(clean, " "),
    };
    printf("refused settings: %d %d %d %d %d %d %d\n", refusals[0], refusals[1], refusals[2],
           refusals[3], refusals[4], refusals[5], refusals[6]);
    quorra_print_job_set_copies(clean, 2u);
    quorra_print_job_set_duplex(clean, QUORRA_DUPLEX_FLIP_LONG_EDGE);
    quorra_print_job_set_pages(clean, "1");
    quorra_print_job_set_paper(clean, "letter");
    /* Where the page lands (ADRs 4869, 4870, 4903): two to a Letter sheet, fitted. */
    quorra_print_job_set_scale(clean, "fit");
    quorra_print_job_set_n_up(clean, 2u);
    quorra_print_job_set_collate(clean, "collated");
    quorra_print_job_set_tray(clean, "cassette");
    quorra_print_job_set_dpi(clean, 150.0f);
    quorra_print_job_set_restrictions(clean, QUORRA_RESTRICT_WARN);
    quorra_print_job_run(clean, &exit_status);
    quorra_print_job_progress(clean, &stage);
    char *report = report_of(clean);
    printf("clean: exit %d, stage %u\n%s\n", exit_status, stage, report ? report : "");
    free(report);
    quorra_print_job_free(clean);

    /* Each page on paper of its own size (quorra-print --paper=auto, ADR 4870), said. */
    quorra_print_job *own = opened(page, page_len, "page.pdf");
    quorra_print_job_set_restrictions(own, QUORRA_RESTRICT_WARN);
    quorra_print_job_set_paper(own, "auto");
    quorra_print_job_run(own, &exit_status);
    report = report_of(own);
    printf("own paper: exit %d\n%s\n", exit_status, report ? report : "");
    free(report);
    quorra_print_job_free(own);

    /* A queue's own tray (ADRs 4949, 4973): the trays the queue offers are listed, and a name it
     * does not offer is taken by the setter and answered when the job is prepared — status 2,
     * naming what the queue offers, or 7 where its capabilities cannot be read. The queue is the
     * one named, else the default. */
    quorra_print_job *drawer = opened(page, page_len, "page.pdf");
    if (argc == 5) {
        quorra_print_job_set_printer(drawer, argv[4]);
    }
    char trays[4096];
    int32_t listed = quorra_print_job_trays(drawer, trays, sizeof trays, &needed, &exit_status);
    printf("trays: status %d, exit %d\n%s\n", listed, exit_status, listed == QUORRA_OK ? trays : "");
    printf("drawer set: %d\n", quorra_print_job_set_tray(drawer, "drawer"));
    quorra_print_job_set_restrictions(drawer, QUORRA_RESTRICT_WARN);
    quorra_print_job_run(drawer, &exit_status);
    report = report_of(drawer);
    printf("drawer: exit %d\n%s\n", exit_status, report ? report : "");
    free(report);
    quorra_print_job_free(drawer);

    /* Every page as the oracle's raster (quorra-print --raster, ADRs 4975, 4997): status 0, and
     * the report names the page's raster as the reader's request. */
    quorra_print_job *raster = opened(page, page_len, "page.pdf");
    quorra_print_job_set_restrictions(raster, QUORRA_RESTRICT_WARN);
    quorra_print_job_set_raster(raster, true);
    quorra_print_job_run(raster, &exit_status);
    report = report_of(raster);
    printf("raster: exit %d\n%s\n", exit_status, report ? report : "");
    free(report);
    quorra_print_job_free(raster);

    /* No fallback on a page XPS holds whole (quorra-print --no-fallback): status 0. With the
     * raster as well, the two contradict each other and preparing stops at status 2. */
    quorra_print_job *strict = opened(page, page_len, "page.pdf");
    quorra_print_job_set_restrictions(strict, QUORRA_RESTRICT_WARN);
    quorra_print_job_set_no_fallback(strict, true);
    quorra_print_job_run(strict, &exit_status);
    printf("no fallback: exit %d\n", exit_status);
    quorra_print_job_free(strict);
    quorra_print_job *both = opened(page, page_len, "page.pdf");
    quorra_print_job_set_restrictions(both, QUORRA_RESTRICT_WARN);
    quorra_print_job_set_no_fallback(both, true);
    quorra_print_job_set_raster(both, true);
    quorra_print_job_prepare(both, &exit_status);
    quorra_print_job_progress(both, &stage);
    report = report_of(both);
    printf("raster and no fallback: exit %d, stage %u\n%s\n", exit_status, stage,
           report ? report : "");
    free(report);
    quorra_print_job_free(both);
    printf("raster null: %d %d\n", quorra_print_job_set_raster(NULL, true),
           quorra_print_job_set_no_fallback(NULL, true));

    /* The GDI route (quorra-print --raster --route gdi, ADRs 5053, 5054, 5082): with the raster,
     * status 0 and the report names the route; alone, preparing stops at status 2. A later
     * phase's word, ipp, is QUORRA_OUT_OF_RANGE and leaves the route as it was. */
    quorra_print_job *gdi = opened(page, page_len, "page.pdf");
    quorra_print_job_set_restrictions(gdi, QUORRA_RESTRICT_WARN);
    quorra_print_job_set_raster(gdi, true);
    printf("route set: %d %d\n", quorra_print_job_set_route(gdi, "gdi"),
           quorra_print_job_set_route(gdi, "ipp") == QUORRA_OUT_OF_RANGE);
    quorra_print_job_run(gdi, &exit_status);
    report = report_of(gdi);
    printf("gdi: exit %d\n%s\n", exit_status, report ? report : "");
    free(report);
    quorra_print_job_free(gdi);
    quorra_print_job *gdi_alone = opened(page, page_len, "page.pdf");
    quorra_print_job_set_route(gdi_alone, "gdi");
    quorra_print_job_run(gdi_alone, &exit_status);
    report = report_of(gdi_alone);
    printf("gdi alone: exit %d\n%s\n", exit_status, report ? report : "");
    free(report);
    quorra_print_job_free(gdi_alone);
    printf("route null: %d\n", quorra_print_job_set_route(NULL, "gdi"));

    /* A budget of one byte: the package passes it, so nothing is handed over (ADR 4709). */
    quorra_print_job *budgeted = opened(page, page_len, "page.pdf");
    quorra_print_job_set_restrictions(budgeted, QUORRA_RESTRICT_WARN);
    quorra_print_job_set_max_spool(budgeted, 1u);
    quorra_print_job_run(budgeted, &exit_status);
    quorra_print_job_progress(budgeted, &stage);
    printf("budgeted: exit %d, stage %u, too large %d\n", exit_status, stage,
           exit_status == QUORRA_PRINT_SPOOL_TOO_LARGE);
    quorra_print_job_free(budgeted);

    /* To a queue: the named one, waited for, or none, which is status 7, said. No copy count is
     * set, so a document's /NumCopies is said and not printed (ADR 4546). */
    quorra_print_job *queued = opened(page, page_len, "page.pdf");
    quorra_print_job_set_package_only(queued, false);
    if (argc == 5) {
        quorra_print_job_set_printer(queued, argv[4]);
        quorra_print_job_set_wait(queued, 120u);
    }
    quorra_print_job_run(queued, &exit_status);
    report = report_of(queued);
    printf("queued: exit %d\n%s\n", exit_status, report ? report : "");
    free(report);
    quorra_print_job_free(queued);

    /* Not a document: stopped at once with status 3, and every step answers the same. */
    quorra_print_job *broken = opened((const unsigned char *)"not a PDF", 9, "broken.pdf");
    quorra_print_job_progress(broken, &stage);
    quorra_print_job_deliver(broken, &exit_status);
    printf("broken: exit %d, stage %u\n", exit_status, stage);
    quorra_print_job_free(broken);

    printf("null: %d\n", quorra_print_job_prepare(NULL, &exit_status));
    free(stamp);
    free(page);
    return 0;
}
