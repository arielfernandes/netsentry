use std::collections::HashMap;
use std::fs;
use std::path::Path;

use netsentry_application::AppError;
use netsentry_application::ports::ProcessResolver;
use netsentry_domain::process::{Process, ProcessId};

pub struct ProcfsProcessResolver {
    proc_root: String,
    users: HashMap<u32, String>,
}

impl Default for ProcfsProcessResolver {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcfsProcessResolver {
    pub fn new() -> Self {
        Self {
            proc_root: "/proc".into(),
            users: load_users("/etc/passwd"),
        }
    }
}

impl ProcessResolver for ProcfsProcessResolver {
    fn resolve(&self, pid: ProcessId) -> Result<Option<Process>, AppError> {
        let dir = Path::new(&self.proc_root).join(pid.0.to_string());
        if !dir.exists() {
            return Ok(None);
        }

        let name = fs::read_to_string(dir.join("comm"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "?".into());

        let command_line = fs::read(dir.join("cmdline")).ok().and_then(parse_cmdline);

        let user = fs::read_to_string(dir.join("status"))
            .ok()
            .and_then(|s| uid_from_status(&s))
            .map(|uid| {
                self.users
                    .get(&uid)
                    .cloned()
                    .unwrap_or_else(|| uid.to_string())
            });

        Ok(Some(Process {
            pid,
            name,
            user,
            command_line,
        }))
    }
}

fn parse_cmdline(raw: Vec<u8>) -> Option<String> {
    let joined = raw
        .split(|b| *b == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect::<Vec<_>>()
        .join(" ");
    if joined.is_empty() {
        None
    } else {
        Some(joined)
    }
}

fn uid_from_status(status: &str) -> Option<u32> {
    status
        .lines()
        .find_map(|line| line.strip_prefix("Uid:"))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|uid| uid.parse().ok())
}

fn load_users(passwd_path: &str) -> HashMap<u32, String> {
    let Ok(content) = fs::read_to_string(passwd_path) else {
        return HashMap::new();
    };
    content
        .lines()
        .filter_map(|line| {
            let mut fields = line.split(':');
            let name = fields.next()?;
            let _password = fields.next()?;
            let uid = fields.next()?.parse().ok()?;
            Some((uid, name.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_uid_from_status() {
        let status = "Name:\tbash\nUid:\t1000\t1000\t1000\t1000\n";
        assert_eq!(uid_from_status(status), Some(1000));
    }

    #[test]
    fn joins_cmdline_null_separated_args() {
        let raw = b"curl\0-s\0https://example.com\0".to_vec();
        assert_eq!(
            parse_cmdline(raw).as_deref(),
            Some("curl -s https://example.com")
        );
    }

    #[test]
    fn empty_cmdline_is_none() {
        assert_eq!(parse_cmdline(vec![0, 0]), None);
    }

    #[test]
    fn parses_passwd_entries() {
        let dir = std::env::temp_dir().join(format!("netsentry_passwd_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("passwd");
        fs::write(
            &path,
            "root:x:0:0:root:/root:/bin/bash\nalice:x:1000:1000::/home/alice:/bin/zsh\n",
        )
        .unwrap();

        let users = load_users(&path.to_string_lossy());

        assert_eq!(users.get(&0).map(String::as_str), Some("root"));
        assert_eq!(users.get(&1000).map(String::as_str), Some("alice"));

        fs::remove_dir_all(&dir).ok();
    }
}
