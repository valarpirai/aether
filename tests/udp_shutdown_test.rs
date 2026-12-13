//! A UDP server stops cleanly on the first Ctrl+C (SIGINT).

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Path of the built `aether` binary next to the test executable.
fn aether_bin() -> PathBuf {
    std::env::current_exe()
        .expect("current_exe")
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("aether")
}

#[test]
fn udp_server_exits_on_first_sigint() {
    let script = std::env::temp_dir().join(format!("aether_udp_sigint_{}.ae", std::process::id()));
    std::fs::write(
        &script,
        "fn main() {\n    let sock = udp_bind(\"127.0.0.1:0\")\n    sock.on_message(fn(data, addr) { })\n    println(\"ready\")\n    sock.listen()\n    println(\"stopped\")\n}\n",
    )
    .expect("write script");

    let mut child = Command::new(aether_bin())
        .arg(&script)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn aether");

    // Wait for the server to report it is about to listen. A fixed sleep is
    // unreliable: a freshly built binary can take over a second to start.
    let (tx, rx) = mpsc::channel();
    let stdout = child.stdout.take().expect("piped stdout");
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
    });
    let ready = rx.recv_timeout(Duration::from_secs(15));

    let outcome = if ready.as_deref() == Ok("ready") {
        // Let `listen()` install its signal handler before interrupting.
        std::thread::sleep(Duration::from_millis(300));
        let sent = Command::new("kill")
            .args(["-INT", &child.id().to_string()])
            .status()
            .expect("run kill");
        assert!(sent.success(), "kill -INT failed");

        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(status) = child.try_wait().expect("try_wait") {
                break Some(status);
            }
            if Instant::now() >= deadline {
                break None;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    } else {
        None
    };

    if outcome.is_none() {
        let _ = child.kill();
        let _ = child.wait();
    }
    let _ = std::fs::remove_file(&script);

    assert_eq!(ready.as_deref(), Ok("ready"), "server never became ready");
    let status = outcome.expect("UDP server still running 5s after one SIGINT");
    assert!(status.success(), "expected a clean exit, got {:?}", status);
}
