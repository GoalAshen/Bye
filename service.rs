use crate::{engine, ipc};
use std::{ffi::OsString, sync::mpsc, time::Duration};
use windows_service::{
    define_windows_service,
    service::{ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType},
    service_control_handler::{self, ServiceControlHandlerResult},
    service_dispatcher,
};

const NAME: &str = "CozmoService";
define_windows_service!(ffi_service_main, service_main);

pub fn run() -> Result<(), windows_service::Error> { service_dispatcher::start(NAME, ffi_service_main) }

fn service_main(_args: Vec<OsString>) { let _ = run_service(); }

fn run_service() -> Result<(), Box<dyn std::error::Error>> {
    let (tx, rx) = mpsc::channel::<()>();
    let handle = service_control_handler::register(NAME, move |c| match c {
        ServiceControl::Stop => { let _ = tx.send(()); ServiceControlHandlerResult::NoError }
        ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
        _ => ServiceControlHandlerResult::NotImplemented,
    })?;
    let set = |state: ServiceState, accept: ServiceControlAccept| handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS, current_state: state, controls_accepted: accept,
        exit_code: ServiceExitCode::Win32(0), checkpoint: 0, wait_hint: Duration::default(), process_id: None,
    });
    set(ServiceState::Running, ServiceControlAccept::STOP)?;
    let shared = ipc::Shared::default();
    ipc::serve(shared.clone());
    engine::run_until(&shared, rx);
    set(ServiceState::Stopped, ServiceControlAccept::empty())?;
    Ok(())
}
