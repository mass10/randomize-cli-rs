extern crate uuid;

use std::ffi::OsStr;
use std::io::Write;
use std::path::Path;
use uuid::Uuid;

/// 新しい名前を生成します。
///
/// # Returns
/// 文字列
fn generate_new_name() -> String {
	let uuid = Uuid::new_v4();
	return uuid.hyphenated().to_string();
}

/// 標準入力から一行の入力を得ます。
///
/// # Returns
/// 入力(改行の手前まで)
fn input() -> String {
	let mut line = String::new();
	match std::io::stdin().read_line(&mut line) {
		Ok(0) => return String::new(),
		Ok(_) => return line.trim().to_string(),
		Err(error) => {
			println!("[ERROR] {}", error);
			return String::new();
		}
	}
}

/// 確認
fn confirm_rename(left: &Path, right: &Path) -> bool {
	println!("> RENAME {}\n>        {}", left.display(), right.display());
	print!("CONTINUE? (y/N)> ");
	// フラッシュに失敗しても確認は続行します。
	let _ = std::io::stdout().flush();
	let line = input().to_uppercase();
	if line == "Y" {
		return true;
	}
	if line == "YES" {
		return true;
	}
	return false;
}

/// ファイルハンドラーの定義
///
/// # Arguments
/// * `e` ファイルのパス
fn on_file_found(e: &Path) -> Result<(), Box<dyn std::error::Error>> {
	let parent = match e.parent() {
		Some(d) => d,
		None => Path::new(""),
	};

	// 新しい名前
	let name = generate_new_name();

	// もとの拡張子
	let ext = match e.extension() {
		Some(s) => s,
		None => OsStr::new(""),
	};

	let new_path = parent.join(&name).with_extension(ext);

	if !confirm_rename(&e, &new_path) {
		return Ok(());
	}

	std::fs::rename(e, new_path)?;

	println!("RENAMED.");

	return Ok(());
}

/// ディレクトリ走査
///
/// # Arguments
/// * `e` パス
/// * `handler` ファイルハンドラー
fn enumerate(e: &Path, handler: &dyn Fn(&Path) -> Result<(), Box<dyn std::error::Error>>) -> Result<(), Box<dyn std::error::Error>> {
	// リンクを辿らずに種別を判定します。
	let file_type = match std::fs::symlink_metadata(e) {
		Ok(metadata) => metadata.file_type(),
		Err(_) => {
			println!("INVALID PATH {}", e.display());
			return Ok(());
		}
	};

	if file_type.is_symlink() {
		// シンボリックリンク、ジャンクションは無視します。
		println!("SKIPPED (LINK) {}", e.display());
		return Ok(());
	} else if file_type.is_dir() {
		// 走査中のリネームで同じファイルが再び列挙されないよう、先に一覧を確定させます。
		let mut paths = Vec::new();
		for entry in std::fs::read_dir(e)? {
			paths.push(entry?.path());
		}
		for path in &paths {
			enumerate(path, handler)?;
		}
		return Ok(());
	} else {
		return handler(e);
	}
}

/// Rust アプリケーションのエントリーポイント
fn main() {
	let args: Vec<String> = std::env::args().collect();
	if args.len() < 2 {
		println!("PATH?");
		return;
	}

	for e in &args[1..] {
		let path = Path::new(e);
		if let Err(error) = enumerate(path, &on_file_found) {
			println!("ERROR: {:?}", error);
			break;
		}
	}
}
