//! The running processes, for "Anexar ao Processo".

#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod proc;

use std::path::{Path, PathBuf};

use rustix::process::{Pid, Signal, kill_process};

#[cfg(target_os = "macos")]
pub use macos::{is_running, list, variable};
#[cfg(not(target_os = "macos"))]
pub use proc::{is_running, list, variable};

/// A running process.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Process {
    pub id: i32,
    /// Name of the program, without the folder.
    pub name: String,
    /// Assembly of a .NET program, such as `Api` for `dotnet /src/bin/Api.dll`.
    pub assembly: Option<String>,
    pub user: String,
    /// Whether it runs as the current user: only those can be debugged.
    pub is_mine: bool,
    pub arguments: Vec<String>,
}

impl Process {
    pub fn is_dotnet(&self) -> bool {
        self.assembly.is_some()
    }

    pub fn command_line(&self) -> String {
        self.arguments.join(" ")
    }

    /// Whether every word of the filter shows up in some column.
    pub fn matches(&self, filter: &str) -> bool {
        let row = format!(
            "{} {} {} {} {}",
            self.name,
            self.id,
            self.assembly.as_deref().unwrap_or_default(),
            self.user,
            self.command_line()
        );
        let row = row.to_lowercase();
        filter.to_lowercase().split_whitespace().all(|word| row.contains(word))
    }
}

/// Asks a program to end, as closing its terminal would.
pub fn end(process: i64) {
    let process = i32::try_from(process).ok().and_then(Pid::from_raw);
    if let Some(process) = process {
        kill_process(process, Signal::TERM).ok();
    }
}

/// Puts first the processes of these projects, then the .NET ones, each group by name.
pub fn sort(processes: &mut [Process], projects: &[String]) {
    processes.sort_by_cached_key(|process| {
        let is_project = process.assembly.as_ref().is_some_and(|name| projects.contains(name));
        (!is_project, !process.is_dotnet(), process.name.to_lowercase(), process.id)
    });
}

fn file_name(path: &str) -> String {
    Path::new(path).file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// `dotnet run` is the CLI itself, named after its command; the program is another process.
fn assembly(name: &str, arguments: &[String]) -> String {
    if name != "dotnet" {
        return name.to_owned();
    }
    let library = arguments
        .iter()
        .skip(1)
        .map(PathBuf::from)
        .find(|argument| argument.extension().is_some_and(|extension| extension == "dll"));
    match (library, arguments.get(1)) {
        (Some(library), _) => library.file_stem().unwrap_or_default().to_string_lossy().into(),
        (None, Some(command)) => format!("dotnet {command}"),
        (None, None) => name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_filter_looks_at_every_column() {
        let process = Process {
            id: 4312,
            name: "dotnet".into(),
            assembly: Some("Api".into()),
            user: "ana".into(),
            is_mine: true,
            arguments: vec!["dotnet".into(), "/src/Api.dll".into()],
        };
        for filter in ["", "api", "431", "ANA", "src dotnet"] {
            assert!(process.matches(filter), "{filter}");
        }
        assert!(!process.matches("worker"));
    }

    #[test]
    fn this_process_is_in_the_list() {
        let id = i32::try_from(std::process::id()).unwrap();
        let own = list().into_iter().find(|process| process.id == id).unwrap();
        assert!(own.is_mine && !own.is_dotnet());
    }
}
