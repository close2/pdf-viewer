//! `--route gdi`'s calls (RFC 0017 section 3.1, ADR 5054): a printer device context under the
//! job's settings, the driver asked `CHECKPNGFORMAT`, and one `StretchDIBits` a strip.
//!
//! What crosses is a band stream's strips — pixels this tree drew and encoded — and settings: the
//! queue's name, the job's name, a `DEVMODE` and the paper a sheet asks for. Microsoft's
//! `StretchDIBits` page states the order kept here: "applications must call the CHECKJPEGFORMAT or
//! CHECKPNGFORMAT escape to verify that the printer recognizes the JPEG or PNG image"
//! (<https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-stretchdibits>), so a PNG
//! job puts every strip to the driver before `StartDoc`, and a strip it refuses stops the job with
//! nothing sent.

use std::sync::Mutex;

use windows::Win32::Graphics::Gdi::{
    BITMAPINFO, BITMAPINFOHEADER, CHECKPNGFORMAT, CreateDCW, DEVMODEW, DIB_RGB_COLORS,
    DM_PAPERLENGTH, DM_PAPERSIZE, DM_PAPERWIDTH, DeleteDC, GetDeviceCaps, HDC, LOGPIXELSX,
    LOGPIXELSY, PHYSICALOFFSETX, PHYSICALOFFSETY, QUERYESCSUPPORT, ResetDCW, SRCCOPY,
    StretchDIBits,
};
use windows::Win32::Graphics::Printing::{ClosePrinter, OpenPrinterW, PRINTER_HANDLE};
use windows::Win32::Storage::Xps::{
    AbortDoc, DOCINFOW, EndDoc, EndPage, ExtEscape, StartDocW, StartPage,
};
use windows::core::{HSTRING, PCWSTR};

use super::{aligned, failed, last_error, refused, status, validate_devmode};
use crate::{
    DeviceGrid, Error, GdiJob, GdiSheet, JobTicket, SheetPaper, Spooled, Transport,
    strip_destination,
};

/// [`check_png`]'s safe face.
pub(crate) fn takes_png(printer: &str, sample: &[u8]) -> Result<bool, Error> {
    // SAFETY: `check_png` deletes the device context it made on every path after it is made, and
    // hands `ExtEscape` the sample's own slice and a four-byte answer buffer, each by its length.
    unsafe { check_png(printer, sample) }
}

/// [`spool_bands`]' safe face.
pub(crate) fn spool(job: &GdiJob<'_>) -> Result<Spooled, Error> {
    // SAFETY: `spool_bands` closes the printer handle and deletes the device context it made on
    // every path; each `StretchDIBits` is given a `BITMAPINFO` built in a buffer aligned for one and
    // holding the header and the whole colour table it names, and bits whose length the band
    // stream's reader checked against the header's rows; a `DEVMODE` is used in a buffer aligned
    // for one and at least as large as the driver's own.
    unsafe { spool_bands(job) }
}

/// A device context on `printer`, under `devmode` where given (`CreateDCW`; GDI ignores the
/// driver's name for a printer).
unsafe fn device_context(printer: &HSTRING, devmode: Option<&[u64]>) -> Result<HDC, Error> {
    let context = CreateDCW(
        PCWSTR::null(),
        printer,
        PCWSTR::null(),
        devmode.map(|buffer| buffer.as_ptr().cast::<DEVMODEW>()),
    );
    if context.is_invalid() {
        return Err(last_error("CreateDCW"));
    }
    Ok(context)
}

/// A device context of the queue's own defaults, asked whether it takes `sample` as `BI_PNG`.
unsafe fn check_png(printer: &str, sample: &[u8]) -> Result<bool, Error> {
    let context = device_context(&HSTRING::from(printer), None)?;
    let taken = png_taken(context, sample);
    let _ = DeleteDC(context);
    Ok(taken)
}

/// `QUERYESCSUPPORT` for `CHECKPNGFORMAT`, then `CHECKPNGFORMAT` of `png`, whose answer is 1 where
/// the driver takes the image.
unsafe fn png_taken(context: HDC, png: &[u8]) -> bool {
    let escape = CHECKPNGFORMAT.cast_signed();
    if ExtEscape(
        context,
        QUERYESCSUPPORT.cast_signed(),
        Some(&escape.to_le_bytes()),
        None,
    ) <= 0
    {
        return false;
    }
    let mut answer = [0_u8; 4];
    ExtEscape(context, escape, Some(png), Some(&mut answer)) > 0 && u32::from_le_bytes(answer) == 1
}

/// The job: its `DEVMODE`, a device context under it, every sheet, and, under `--wait`, the job
/// followed by its number.
unsafe fn spool_bands(job: &GdiJob<'_>) -> Result<Spooled, Error> {
    let name = HSTRING::from(job.printer);
    let mut handle = PRINTER_HANDLE::default();
    OpenPrinterW(&name, &raw mut handle, None).map_err(failed("OpenPrinterW"))?;
    let devmode = job_devmode(handle, &name, job.ticket);
    let _ = ClosePrinter(handle);
    let mut devmode = devmode?;
    let context = device_context(&name, Some(&devmode))?;
    let printed = print_document(context, &mut devmode, job);
    let _ = DeleteDC(context);
    let (pages, number) = printed?;
    let waited = job.wait.map(|ceiling| {
        status::follow(
            job.printer,
            &Mutex::new(status::Seen::of_job(number)),
            ceiling,
        )
    });
    Ok(Spooled {
        pages,
        target: Transport::GdiBands { png: job.png },
        job: Some(number),
        waited,
    })
}

/// The job's settings as the `DEVMODE` its device context is made under: a ticket this tree wrote
/// converted by the driver at job scope and validated (as `--choose`'s tray is, ADR 4974), or the
/// dialog's whole `DEVMODE` as it returned it.
unsafe fn job_devmode(
    handle: PRINTER_HANDLE,
    name: &HSTRING,
    ticket: JobTicket<'_>,
) -> Result<Vec<u64>, Error> {
    match ticket {
        JobTicket::Markup(markup) => {
            let mut buffer = super::dialog::ticket_devmode(handle, name, markup)?;
            validate_devmode(handle, name, &mut buffer)?;
            Ok(buffer)
        }
        JobTicket::Devmode(bytes) => {
            if bytes.len() < size_of::<DEVMODEW>() {
                return Err(refused(
                    "CreateDCW",
                    "the dialog's DEVMODE is shorter than a DEVMODEW",
                ));
            }
            let length = u32::try_from(bytes.len())
                .map_err(|_| refused("CreateDCW", "a DEVMODE past 4 GiB"))?;
            let mut buffer = aligned(length);
            std::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                buffer.as_mut_ptr().cast::<u8>(),
                bytes.len(),
            );
            Ok(buffer)
        }
    }
}

/// Every PNG strip put to the driver, then `StartDoc`, the sheets and `EndDoc` — or `AbortDoc`
/// where a sheet failed, so no half job is left in the queue. Answers the pages and the job's
/// number.
unsafe fn print_document(
    context: HDC,
    devmode: &mut [u64],
    job: &GdiJob<'_>,
) -> Result<(u32, u32), Error> {
    if job.png {
        for (number, sheet) in job.sheets.iter().enumerate() {
            for strip in &sheet.sheet.strips {
                if !png_taken(context, strip.bits) {
                    return Err(refused(
                        "CHECKPNGFORMAT",
                        format!(
                            "the driver does not take the PNG strip at row {} of sheet {}, so \
                             nothing was sent",
                            strip.top,
                            number.saturating_add(1)
                        ),
                    ));
                }
            }
        }
    }
    let document = HSTRING::from(job.name);
    let information = DOCINFOW {
        cbSize: i32::try_from(size_of::<DOCINFOW>()).unwrap_or(i32::MAX),
        lpszDocName: PCWSTR(document.as_ptr()),
        ..DOCINFOW::default()
    };
    let number = StartDocW(context, &raw const information);
    if number <= 0 {
        return Err(last_error("StartDocW"));
    }
    let mut pages = 0_u32;
    for sheet in &job.sheets {
        if let Err(error) = print_sheet(context, devmode, sheet, job.dpi) {
            let _ = AbortDoc(context);
            return Err(error);
        }
        pages = pages.saturating_add(1);
    }
    if EndDoc(context) <= 0 {
        return Err(last_error("EndDoc"));
    }
    Ok((pages, number.cast_unsigned()))
}

/// One sheet: the paper it asks for, then a page of its strips.
unsafe fn print_sheet(
    context: HDC,
    devmode: &mut [u64],
    sheet: &GdiSheet<'_>,
    dpi: f32,
) -> Result<(), Error> {
    if let Some(paper) = sheet.paper {
        let fields = &mut *devmode.as_mut_ptr().cast::<DEVMODEW>();
        match paper {
            SheetPaper::Number(number) => {
                fields.Anonymous1.Anonymous1.dmPaperSize = number;
                fields.dmFields |= DM_PAPERSIZE;
                fields.dmFields &= !(DM_PAPERWIDTH | DM_PAPERLENGTH);
            }
            SheetPaper::Tenths { width, length } => {
                fields.Anonymous1.Anonymous1.dmPaperSize = 0;
                fields.Anonymous1.Anonymous1.dmPaperWidth = width;
                fields.Anonymous1.Anonymous1.dmPaperLength = length;
                fields.dmFields |= DM_PAPERWIDTH | DM_PAPERLENGTH;
                fields.dmFields &= !DM_PAPERSIZE;
            }
        }
        if ResetDCW(context, devmode.as_ptr().cast::<DEVMODEW>()).is_invalid() {
            return Err(last_error("ResetDCW"));
        }
    }
    if StartPage(context) <= 0 {
        return Err(last_error("StartPage"));
    }
    let grid = DeviceGrid {
        dpi: (
            GetDeviceCaps(Some(context), LOGPIXELSX),
            GetDeviceCaps(Some(context), LOGPIXELSY),
        ),
        offset: (
            GetDeviceCaps(Some(context), PHYSICALOFFSETX),
            GetDeviceCaps(Some(context), PHYSICALOFFSETY),
        ),
    };
    if grid.dpi.0 <= 0 || grid.dpi.1 <= 0 {
        return Err(refused(
            "GetDeviceCaps",
            "the device context states no resolution",
        ));
    }
    for strip in &sheet.sheet.strips {
        draw_strip(context, grid, dpi, strip)?;
    }
    if EndPage(context) <= 0 {
        return Err(last_error("EndPage"));
    }
    Ok(())
}

/// One strip, one `StretchDIBits`: its `BITMAPINFO` — the header the band stream states, and the
/// 256 greys after it for a grey strip — and its bits, onto the paper where its rows are.
unsafe fn draw_strip(
    context: HDC,
    grid: DeviceGrid,
    dpi: f32,
    strip: &print_job::gdi::StripRead<'_>,
) -> Result<(), Error> {
    let palette = if strip.colours_used() > 0 {
        print_job::gdi::grey_palette()
    } else {
        Vec::new()
    };
    let width = i32::try_from(strip.width).unwrap_or(i32::MAX);
    let height = i32::try_from(strip.height).unwrap_or(i32::MAX);
    let header = BITMAPINFOHEADER {
        biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).unwrap_or(u32::MAX),
        biWidth: width,
        biHeight: height,
        biPlanes: 1,
        biBitCount: strip.bit_count(),
        biCompression: strip.compression(),
        biSizeImage: u32::try_from(strip.bits.len()).unwrap_or(u32::MAX),
        biXPelsPerMeter: 0,
        biYPelsPerMeter: 0,
        biClrUsed: strip.colours_used(),
        biClrImportant: 0,
    };
    let bytes =
        size_of::<BITMAPINFO>().max(size_of::<BITMAPINFOHEADER>().saturating_add(palette.len()));
    let mut information = aligned(u32::try_from(bytes).unwrap_or(u32::MAX));
    information
        .as_mut_ptr()
        .cast::<BITMAPINFOHEADER>()
        .write(header);
    std::ptr::copy_nonoverlapping(
        palette.as_ptr(),
        information
            .as_mut_ptr()
            .cast::<u8>()
            .add(size_of::<BITMAPINFOHEADER>()),
        palette.len(),
    );
    let [x, y, across, down] = strip_destination(grid, dpi, strip.top, strip.height, strip.width);
    let drawn = StretchDIBits(
        context,
        x,
        y,
        across,
        down,
        0,
        0,
        width,
        height,
        Some(strip.bits.as_ptr().cast()),
        information.as_ptr().cast::<BITMAPINFO>(),
        DIB_RGB_COLORS,
        SRCCOPY,
    );
    if drawn <= 0 {
        return Err(last_error("StretchDIBits"));
    }
    Ok(())
}
