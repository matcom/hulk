use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};

#[test]
fn run_and_check_files() -> std::io::Result<()> {
    let path = std::env::temp_dir().join(format!("hulk-cli-{}.hulk", std::process::id()));
    let run = |cmd: &str, src: &str, stdin: &[u8]| -> std::io::Result<std::process::Output> {
        fs::write(&path, src)?;
        let mut child = Command::new(env!("CARGO_BIN_EXE_hulk"))
            .arg(cmd)
            .arg(&path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut pipe) = child.stdin.take() {
            pipe.write_all(stdin)?;
        }
        child.wait_with_output()
    };
    let src = "print(readLine()! @@ 2^3)";
    let checked = run("check", src, b"")?;
    assert!(checked.status.success() && checked.stdout.is_empty() && checked.stderr.is_empty());
    let ok = run("run", src, b"Total\n")?;
    assert!(ok.status.success() && ok.stderr.is_empty());
    assert_eq!(ok.stdout, b"Total 8\n");
    let silent = run("run", "2+3", b"")?;
    assert!(silent.status.success() && silent.stdout.is_empty());
    let bad = run("run", "{print(1);\n\"é\"+1}", b"")?;
    assert_eq!(bad.status.code(), Some(1));
    assert!(bad.stdout.is_empty());
    assert!(String::from_utf8_lossy(&bad.stderr).contains(":2:4: check operand_type"));
    let eof = run("run", "{print(1);readLine()!}", b"")?;
    assert_eq!(eof.status.code(), Some(1));
    assert_eq!(eof.stdout, b"1\n");
    assert!(
        String::from_utf8_lossy(&eof.stderr).contains(":1:21: runtime empty_option: readLine()!")
    );
    let traversal = run("run", "for (i in range(3,0,-1)) print(i)", b"")?;
    assert!(traversal.status.success() && traversal.stderr.is_empty());
    assert_eq!(traversal.stdout, b"3\n2\n1\n");
    let zero = run("run", "range(debug(3), debug(3), debug(0))", b"")?;
    assert_eq!(zero.status.code(), Some(1));
    assert!(zero.stdout.is_empty());
    assert_eq!(
        String::from_utf8(zero.stderr).ok(),
        Some(format!(
            "3 = 3\n3 = 3\n0 = 0\n{}:1:27: runtime zero_step: zero range step\n",
            path.display()
        ))
    );
    let usage = run("other", "1", b"")?;
    assert_eq!(usage.status.code(), Some(2));
    fs::remove_file(path)
}
