pub mod infrai_queue;
pub mod property_jobs;

pub use property_jobs::{JobKind, MaintenanceJob, JobDecision, decide_job};

/// Small executor for the async boundary used by this example.
pub fn run_async<T>(future: impl std::future::Future<Output = T>) -> T {
    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

    fn noop(_: *const ()) {}
    fn clone(_: *const ()) -> RawWaker { RawWaker::new(std::ptr::null(), &VTABLE) }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut context = Context::from_waker(&waker);
    let mut future = Box::pin(future);
    loop {
        match Pin::new(&mut future).poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poison_maintenance_request_is_sent_to_dead_letter_queue() {
        let job = MaintenanceJob {
            id: "m-104".into(),
            kind: JobKind::MaintenanceRequest,
            attempts: 3,
            payload: "broken appliance".into(),
        };
        assert_eq!(decide_job(&job), JobDecision::DeadLetter);
    }
}
