//! 速さの計測が、同じ機械で動くほかの仕事と重ならないようにする。
//!
//! ロックは OS のものを使う。途中で止められても、OS が外すので残らない

use crate::misuse;
use std::fs::{File, OpenOptions, TryLockError};
use std::process::{Command, ExitStatus};

/// ロックを持った ultra が起動した印。その中で走る ultra は待たない（待つと、自分の終わりを待って止まる）
pub const HELD: &str = "ULTRA_HELD";

/// 答え合わせ・ビルド・試験は、何人でも同時にできる（`alone` が偽）。計測は 1 人だけで、ほかの仕事とも重ならない（真）。
/// 返したものを手放すと、ロックが外れる
pub fn wait(alone: bool) -> Option<File> {
    if std::env::var_os(HELD).is_some() {
        if alone {
            eprintln!("note: timing inside another ultra, so other work may overlap and blur the numbers");
        }
        return None;
    }
    take(alone).map_err(|e| eprintln!("note: cannot queue for timing ({e}). Make sure nothing else is being timed right now")).ok()
}

fn take(alone: bool) -> std::io::Result<File> {
    let (turn, busy) = (open("ultra-turn.lock")?, open("ultra-busy.lock")?);
    let mut told = false;
    // 先に順番を取る。計測が待っている間は、新しい仕事も始まらない
    hold(&turn, true, &mut told)?;
    hold(&busy, alone, &mut told)?;
    Ok(busy)
}
fn open(name: &str) -> std::io::Result<File> {
    let path = std::env::temp_dir().join(name);
    // 別の利用者が作ったファイルには書けない。読むだけでもロックはかかる
    OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&path).or_else(|_| File::open(&path))
}
fn hold(file: &File, alone: bool, told: &mut bool) -> std::io::Result<()> {
    match if alone { file.try_lock() } else { file.try_lock_shared() } {
        Ok(()) => return Ok(()),
        Err(TryLockError::Error(e)) => return Err(e),
        Err(TryLockError::WouldBlock) => {}
    }
    if !std::mem::replace(told, true) {
        eprintln!("waiting for another timing or job to finish");
    }
    if alone { file.lock() } else { file.lock_shared() }
}

/// `ultra busy -- コマンド`：計測と重ならないように走らせて、そのコマンドの終了コードを返す
pub fn busy(mut args: Vec<String>) -> u8 {
    if args.first().is_some_and(|a| a == "--") {
        args.remove(0);
    }
    let Some((program, rest)) = args.split_first() else { misuse("name a command to run (e.g. ultra busy -- cargo build --release)") };
    let _turn = wait(false);
    match Command::new(program).args(rest).env(HELD, "1").status() {
        Ok(status) => code(status).try_into().unwrap_or(1),
        Err(e) => misuse(&format!("cannot start {program} ({e})")),
    }
}

/// 終了コード。シグナルで止まったときは、その番号に - を付ける
pub fn code(status: ExitStatus) -> i32 {
    #[cfg(unix)]
    if let Some(signal) = std::os::unix::process::ExitStatusExt::signal(&status) {
        return -signal;
    }
    status.code().unwrap_or(-1)
}
