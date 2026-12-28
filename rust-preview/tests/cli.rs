// SPDX-License-Identifier: LGPL-3.0-or-later
use std::{io::Write,process::{Command,Stdio}};
fn call(input:&[u8])->std::process::Output{
    let mut c=Command::new(env!("CARGO_BIN_EXE_route-preview")).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(input).unwrap();c.wait_with_output().unwrap()
}
#[test]fn output_and_exit(){let v=call(b"S...G\n");assert!(v.status.success());assert!(String::from_utf8(v.stdout).unwrap().contains("\"length\":4.000000000000"));}
#[test]fn disconnected(){let v=call(b"S#\n#G");assert!(v.status.success());assert!(String::from_utf8(v.stdout).unwrap().contains("no_route"));}
#[test]fn bad_input(){let v=call(b"\xff");assert_eq!(v.status.code(),Some(2));assert!(v.stdout.is_empty());assert_eq!(String::from_utf8(v.stderr).unwrap().trim(),"invalid_encoding");}
#[test]fn too_large(){let v=call(&vec![b'.';20001]);assert_eq!(v.status.code(),Some(2));assert!(v.stdout.is_empty());}
