//! `--wait`'s calls: the Print Document Package API's status sink, which names the job, and
//! `GetJob`, which says whether the queue still holds it (ADR 4543). What the observations mean is
//! [`crate::wait`]'s.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use windows::Win32::Foundation::{E_NOTIMPL, ERROR_INVALID_PARAMETER, WIN32_ERROR};
use windows::Win32::Graphics::Printing::{
    ClosePrinter, GetJobW, JOB_INFO_1W, OpenPrinterW, PRINTER_HANDLE,
};
use windows::Win32::Storage::Xps::Printing::{
    IPrintDocumentPackageStatusEvent, IPrintDocumentPackageTarget,
    PrintDocumentPackageCompletion_Canceled as CANCELED,
    PrintDocumentPackageCompletion_Completed as COMPLETED,
    PrintDocumentPackageCompletion_Failed as FAILED, PrintDocumentPackageStatus,
};
use windows::Win32::System::Com::{
    DISPATCH_FLAGS, DISPPARAMS, EXCEPINFO, IConnectionPoint, IConnectionPointContainer,
    IDispatch_Impl, ITypeInfo,
};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{GUID, HSTRING, Interface, PCWSTR};

use super::{aligned, failed};
use crate::Error;
use crate::wait::{Completion, Ended, Observation};

/// What the status sink has heard.
#[derive(Debug, Default)]
pub(super) struct Seen {
    /// The job's number in the queue, from the first report that carries one.
    job: Option<u32>,
    /// The last completion reported.
    completion: Option<Completion>,
}

impl Seen {
    /// A job whose number is known from the start, as `StartDoc` returns it on the GDI route
    /// (ADR 5054): followed by `GetJob` alone, as no status event reports on it.
    pub(super) fn of_job(job: u32) -> Self {
        Self {
            job: Some(job),
            completion: None,
        }
    }
}

/// The sink, in a module of its own so that the lints its generated code trips are expected
/// there and nowhere else.
mod sink {
    #![expect(
        clippy::inline_always,
        clippy::ref_as_ptr,
        reason = "the `implement` macro's expansion, which this crate does not write"
    )]

    use std::sync::{Arc, Mutex};

    use windows::Win32::Storage::Xps::Printing::{
        IPrintDocumentPackageStatusEvent, IPrintDocumentPackageStatusEvent_Impl,
        PrintDocumentPackageStatus,
    };
    use windows::core::implement;

    use super::{Seen, record};

    /// The sink the Print Document Package target reports to. It is called on a thread of the
    /// multithreaded apartment, so what it hears goes behind a lock.
    #[implement(IPrintDocumentPackageStatusEvent)]
    pub(super) struct Sink {
        pub(super) seen: Arc<Mutex<Seen>>,
    }

    impl IPrintDocumentPackageStatusEvent_Impl for Sink_Impl {
        fn PackageStatusUpdated(
            &self,
            status: *const PrintDocumentPackageStatus,
        ) -> windows::core::Result<()> {
            // SAFETY: the target passes a pointer to a status record that lives for the call, or
            // null, which `record` answers by recording nothing.
            unsafe { record(&self.seen, status) };
            Ok(())
        }
    }
}

use sink::{Sink, Sink_Impl};

/// The interface's four `IDispatch` methods, none of which a caller of a status sink uses: the
/// target calls `PackageStatusUpdated` through the vtable.
impl IDispatch_Impl for Sink_Impl {
    fn GetTypeInfoCount(&self) -> windows::core::Result<u32> {
        Ok(0)
    }

    fn GetTypeInfo(&self, _: u32, _: u32) -> windows::core::Result<ITypeInfo> {
        Err(E_NOTIMPL.into())
    }

    fn GetIDsOfNames(
        &self,
        _: *const GUID,
        _: *const PCWSTR,
        _: u32,
        _: u32,
        _: *mut i32,
    ) -> windows::core::Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn Invoke(
        &self,
        _: i32,
        _: *const GUID,
        _: u32,
        _: DISPATCH_FLAGS,
        _: *const DISPPARAMS,
        _: *mut VARIANT,
        _: *mut EXCEPINFO,
        _: *mut u32,
    ) -> windows::core::Result<()> {
        Err(E_NOTIMPL.into())
    }
}

/// One status report kept: the job's number the first time one is non-zero, and the completion.
unsafe fn record(seen: &Mutex<Seen>, status: *const PrintDocumentPackageStatus) {
    let Some(status) = status.as_ref() else {
        return;
    };
    let mut seen = seen.lock().unwrap_or_else(PoisonError::into_inner);
    if seen.job.is_none() && status.JobId != 0 {
        seen.job = Some(status.JobId);
    }
    seen.completion = Some(match status.Completion {
        COMPLETED => Completion::Completed,
        CANCELED => Completion::Canceled,
        FAILED => Completion::Failed,
        _ => Completion::InProgress,
    });
}

/// A sink connected to a target, and the cookie that disconnects it.
pub(super) struct Connection {
    point: IConnectionPoint,
    cookie: u32,
}

/// Connects a sink holding `seen` to `target`'s status events.
pub(super) unsafe fn connect(
    target: &IPrintDocumentPackageTarget,
    seen: &Arc<Mutex<Seen>>,
) -> Result<Connection, Error> {
    let container: IConnectionPointContainer = target.cast().map_err(failed(
        "IPrintDocumentPackageTarget as IConnectionPointContainer",
    ))?;
    let point = container
        .FindConnectionPoint(&IPrintDocumentPackageStatusEvent::IID)
        .map_err(failed("IConnectionPointContainer::FindConnectionPoint"))?;
    let sink: IPrintDocumentPackageStatusEvent = Sink {
        seen: Arc::clone(seen),
    }
    .into();
    let cookie = point
        .Advise(&sink)
        .map_err(failed("IConnectionPoint::Advise"))?;
    Ok(Connection { point, cookie })
}

/// Disconnects the sink. A sink that will not disconnect is released with the target, so its
/// failure changes nothing the job did, and it is not reported over the job's own outcome.
pub(super) unsafe fn disconnect(connection: &Connection) {
    let _ = connection.point.Unadvise(connection.cookie);
}

/// The job's number, where a status report carried one.
pub(super) fn job_number(seen: &Mutex<Seen>) -> Option<u32> {
    seen.lock().unwrap_or_else(PoisonError::into_inner).job
}

/// Follows the job on `printer` until [`crate::wait::wait`] says how it ended or `ceiling`
/// passes. A queue that cannot be opened ends the wait with that said.
pub(super) unsafe fn follow(printer: &str, seen: &Mutex<Seen>, ceiling: Duration) -> Ended {
    let name = HSTRING::from(printer);
    let mut handle = PRINTER_HANDLE::default();
    if let Err(error) = OpenPrinterW(&name, &raw mut handle, None) {
        return Ended::StillQueued(format!(
            "the queue could not be opened to follow the job: {}",
            error.message()
        ));
    }
    let ended = crate::wait::wait(
        ceiling,
        || {
            let (job, completion) = {
                let seen = seen.lock().unwrap_or_else(PoisonError::into_inner);
                (seen.job, seen.completion)
            };
            let queued = match job {
                Some(job) => queued(handle, job),
                // Until a report names the job, it is taken to be on its way, unless the print
                // system already reports it done.
                None if completion == Some(Completion::Completed) => None,
                None => Some(0),
            };
            Observation { queued, completion }
        },
        std::thread::sleep,
    );
    let _ = ClosePrinter(handle);
    ended
}

/// The job's `JOB_STATUS_*` bits (`GetJobW`, level 1); `None` where the queue has no such job,
/// which `GetJobW` says with `ERROR_INVALID_PARAMETER`. Any other failure is read as a job still
/// held, so that a wait never reports a job printed on a call that did not answer.
unsafe fn queued(handle: PRINTER_HANDLE, job: u32) -> Option<u32> {
    let mut needed = 0_u32;
    // The first call asks the size, and fails by design.
    let _ = GetJobW(handle, job, 1, None, &raw mut needed);
    if needed == 0 {
        return gone_or_held();
    }
    let mut buffer = aligned(needed);
    let bytes = std::slice::from_raw_parts_mut(
        buffer.as_mut_ptr().cast::<u8>(),
        usize::try_from(needed).unwrap_or(0),
    );
    if !GetJobW(handle, job, 1, Some(bytes), &raw mut needed).as_bool() {
        return gone_or_held();
    }
    Some((*buffer.as_ptr().cast::<JOB_INFO_1W>()).Status)
}

/// `None` where the last error says the queue has no such job, else a job held with no bits.
fn gone_or_held() -> Option<u32> {
    let error = windows::core::Error::from_thread();
    if error.code() == WIN32_ERROR::to_hresult(ERROR_INVALID_PARAMETER) {
        None
    } else {
        Some(0)
    }
}
