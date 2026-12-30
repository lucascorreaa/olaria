//! Processes from the system calls of macOS, which has no `/proc`.

use std::collections::HashSet;

use sysinfo::{
    Pid, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System, UpdateKind, Users,
};

use super::{Process, assembly, file_name};

/// The processes of the machine, in no particular order.
pub fn list() -> Vec<Process> {
    let details = ProcessRefreshKind::nothing()
        .with_cmd(UpdateKind::Always)
        .with_user(UpdateKind::Always)
        .without_tasks();
    let Ok(mut system) = System::new() else { return Vec::new() };
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, details);
    let users = Users::new_with_refreshed_list().ok();
    let own = rustix::process::getuid().as_raw();
    let runtimes = runtimes();
    let processes = system.processes().iter().filter_map(|(id, process)| {
        let id = i32::try_from(id.as_u32()).ok()?;
        let mut arguments: Vec<_> =
            process.cmd().iter().map(|it| it.to_string_lossy().into_owned()).collect();
        // The arguments of someone else's process cannot be read: the name has to do.
        if arguments.first().is_none_or(String::is_empty) {
            arguments = vec![process.name().to_string_lossy().into_owned()];
        }
        let name = file_name(arguments.first()?);
        let assembly = runtimes.contains(&id).then(|| assembly(&name, &arguments));
        let owner = process.user_id();
        let user = match users
            .as_ref()
            .zip(owner)
            .and_then(|(users, owner)| users.get_user_by_id(owner))
        {
            Some(user) => user.name().to_owned(),
            None => owner.map(|owner| owner.to_string()).unwrap_or_default(),
        };
        let is_mine = owner.is_some_and(|owner| **owner == own);
        Some(Process { id, name, assembly, user, is_mine, arguments })
    });
    processes.collect()
}

/// The programs with a .NET runtime: each one opens a diagnostic socket named after itself.
fn runtimes() -> HashSet<i32> {
    let sockets = std::fs::read_dir(std::env::temp_dir()).into_iter().flatten().flatten();
    let id = |name: &str| name.strip_prefix("dotnet-diagnostic-")?.split('-').next()?.parse().ok();
    sockets.filter_map(|socket| id(socket.file_name().to_str()?)).collect()
}

fn read(process: i64, details: ProcessRefreshKind) -> Option<(System, Pid)> {
    let process = Pid::from_u32(u32::try_from(process).ok()?);
    let mut system = System::new().ok()?;
    system.refresh_processes_specifics(ProcessesToUpdate::Some(&[process]), true, details);
    Some((system, process))
}

/// Whether the program is still there, and not just waiting for its parent to notice its end.
pub fn is_running(process: i64) -> bool {
    let found = read(process, ProcessRefreshKind::nothing().without_tasks());
    found.is_some_and(|(system, id)| {
        system.process(id).is_some_and(|it| it.status() != ProcessStatus::Zombie)
    })
}

/// A variable the program started with.
pub fn variable(process: i64, name: &str) -> Option<String> {
    let details = ProcessRefreshKind::nothing().with_environ(UpdateKind::Always).without_tasks();
    let (system, id) = read(process, details)?;
    let mut variables = system.process(id)?.environ().iter().map(|it| it.to_string_lossy());
    variables.find_map(|it| Some(it.strip_prefix(name)?.strip_prefix('=')?.to_owned()))
}
