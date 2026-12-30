// Copyright 2026 agwlvssainokuni
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::fs;
use std::path::Path;
use std::time::SystemTime;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::tempdir;

fn neatnik() -> Command {
    Command::cargo_bin("neatnik").unwrap()
}

// 代替の`std::fs::set_times`はRust 1.99以降でのみ利用できるため、MSRVを保つ目的で`filetime`を使い続ける
#[allow(deprecated)]
fn set_old_mtime(path: &Path) {
    let old = SystemTime::now() - std::time::Duration::from_secs(3600 * 24 * 3650);
    filetime::set_file_mtime(path, filetime::FileTime::from_system_time(old)).unwrap();
}

fn write_job_config(path: &Path, basedir: &Path, destination: &Path) {
    let content = format!(
        r#"
jobs:
  - name: test-job
    stages:
      - type: archive
        name: test-job-archive
        targets:
          - basedir: "{basedir}"
            include: ["*.log"]
        after_days: 0
        format: gzip
        bundle: none
      - type: relocate
        targets:
          - basedir: "{basedir}"
            include: ["*.gz"]
        after_days: 0
        destination: "{destination}"
        layout: preserve
        on_conflict: rename
      - type: delete
        targets:
          - basedir: "{destination}"
            include: ["**/*"]
        after_days: 0
"#,
        basedir = basedir.display(),
        destination = destination.display()
    );
    fs::write(path, content).unwrap();
}

#[test]
fn no_args_shows_the_welcome_guide() {
    neatnik()
        .assert()
        .success()
        .stdout(predicate::str::contains("Getting started"))
        .stdout(predicate::str::contains("neatnik init"));
}

#[test]
fn init_creates_a_sample_config_file() {
    let dir = tempdir().unwrap();
    let output = dir.path().join("config.yaml");

    neatnik()
        .args(["init", "--output"])
        .arg(&output)
        .assert()
        .success()
        .stdout(predicate::str::contains("wrote a sample configuration"));

    assert!(output.exists());
    let content = fs::read_to_string(&output).unwrap();
    assert!(content.contains("jobs:"));
}

#[test]
fn init_generates_an_english_commented_config_by_default() {
    let dir = tempdir().unwrap();
    let output = dir.path().join("config.yaml");

    neatnik()
        .env_remove("LANG")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .args(["init", "--output"])
        .arg(&output)
        .assert()
        .success();

    let content = fs::read_to_string(&output).unwrap();
    assert!(content.starts_with("# neatnik sample configuration file"));
}

#[test]
fn init_lang_ja_generates_a_japanese_commented_config() {
    let dir = tempdir().unwrap();
    let output = dir.path().join("config.yaml");

    neatnik()
        .args(["--lang", "ja", "init", "--output"])
        .arg(&output)
        .assert()
        .success();

    let content = fs::read_to_string(&output).unwrap();
    assert!(content.starts_with("# neatnik サンプル設定ファイル"));
}

#[test]
fn init_refuses_to_overwrite_without_force() {
    let dir = tempdir().unwrap();
    let output = dir.path().join("config.yaml");
    fs::write(&output, "existing content").unwrap();

    neatnik()
        .args(["init", "--output"])
        .arg(&output)
        .assert()
        .failure()
        .stderr(predicate::str::contains("--force"));

    assert_eq!(fs::read_to_string(&output).unwrap(), "existing content");
}

#[test]
fn init_overwrites_when_forced() {
    let dir = tempdir().unwrap();
    let output = dir.path().join("config.yaml");
    fs::write(&output, "existing content").unwrap();

    neatnik()
        .args(["init", "--output"])
        .arg(&output)
        .arg("--force")
        .assert()
        .success();

    let content = fs::read_to_string(&output).unwrap();
    assert!(content.contains("jobs:"));
}

#[test]
fn validate_reports_a_helpful_message_when_config_is_missing() {
    let dir = tempdir().unwrap();
    let missing = dir.path().join("no-such-config.yaml");

    neatnik()
        .args(["validate", "--config"])
        .arg(&missing)
        .assert()
        .failure()
        .stderr(predicate::str::contains("neatnik init"));
}

#[test]
fn validate_succeeds_for_a_well_formed_config() {
    let source_dir = tempdir().unwrap();
    let dest_dir = tempdir().unwrap();
    let config_path = source_dir.path().join("config.yaml");
    write_job_config(&config_path, source_dir.path(), dest_dir.path());

    neatnik()
        .args(["validate", "--config"])
        .arg(&config_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("configuration is valid"));
}

#[test]
fn validate_rejects_an_unknown_now_format() {
    let source_dir = tempdir().unwrap();
    let dest_dir = tempdir().unwrap();
    let config_path = source_dir.path().join("config.yaml");
    write_job_config(&config_path, source_dir.path(), dest_dir.path());

    neatnik()
        .args(["validate", "--config"])
        .arg(&config_path)
        .args(["--now", "not-a-date"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--now"));
}

#[test]
fn list_shows_configured_jobs() {
    let source_dir = tempdir().unwrap();
    let dest_dir = tempdir().unwrap();
    let config_path = source_dir.path().join("config.yaml");
    write_job_config(&config_path, source_dir.path(), dest_dir.path());

    neatnik()
        .args(["list", "--config"])
        .arg(&config_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("test-job"));
}

#[test]
fn run_dry_run_reports_counts_without_touching_files() {
    let source_dir = tempdir().unwrap();
    let dest_dir = tempdir().unwrap();
    let log_file = source_dir.path().join("app.log");
    fs::write(&log_file, b"hello").unwrap();
    set_old_mtime(&log_file);

    let config_path = source_dir.path().join("config.yaml");
    write_job_config(&config_path, source_dir.path(), dest_dir.path());

    // 新設計(ステージ独立スキャン)では、dry-runはarchiveの出力を実際には作らないため、
    // 後続のrelocate/deleteは自身のtargetsで何も発見できず0件になる(意図した挙動)
    neatnik()
        .args(["run", "--config"])
        .arg(&config_path)
        .arg("--dry-run")
        .assert()
        .success()
        .stderr(predicate::str::contains("archived 1"))
        .stderr(predicate::str::contains("relocated 0"))
        .stderr(predicate::str::contains("deleted 0"));

    assert!(
        log_file.exists(),
        "dry-run must not touch the original file"
    );
}

#[test]
fn run_sends_structured_evidence_logs_to_stdout_and_summary_to_stderr() {
    let source_dir = tempdir().unwrap();
    let dest_dir = tempdir().unwrap();
    let log_file = source_dir.path().join("app.log");
    fs::write(&log_file, b"hello").unwrap();
    set_old_mtime(&log_file);

    let config_path = source_dir.path().join("config.yaml");
    write_job_config(&config_path, source_dir.path(), dest_dir.path());

    // 構造化ログ(エビデンス)は標準出力、人間向けサマリは標準エラー出力に分離する方針(2026-08-02)
    neatnik()
        .env("RUST_LOG", "info")
        .args(["run", "--config"])
        .arg(&config_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("\"archived file\""))
        .stdout(predicate::str::contains("app.log"))
        .stderr(predicate::str::contains("archived 1"))
        .stderr(predicate::str::contains("archived file").not());
}

/// 圧縮の成功イベント(info)と、セーフティブレーキ発動の警告(warn)が1回の実行で両方発生する設定を書く
fn write_config_emitting_info_and_warn(path: &Path, archive_dir: &Path, delete_dir: &Path) {
    for file in [archive_dir.join("app.log"), delete_dir.join("old.log")] {
        fs::write(&file, b"hello").unwrap();
        set_old_mtime(&file);
    }
    let content = format!(
        r#"
jobs:
  - name: test-job
    stages:
      - type: archive
        name: test-job-archive
        targets:
          - basedir: '{archive_dir}'
            include: ["*.log"]
      - type: delete
        targets:
          - basedir: '{delete_dir}'
            include: ["*.log"]
        safety_brake:
          enforce: true
          count_threshold: 0
"#,
        archive_dir = archive_dir.display(),
        delete_dir = delete_dir.display()
    );
    fs::write(path, content).unwrap();
}

#[test]
fn run_logs_warnings_but_not_info_events_when_rust_log_is_unset() {
    let config_dir = tempdir().unwrap();
    let archive_dir = tempdir().unwrap();
    let delete_dir = tempdir().unwrap();
    let config_path = config_dir.path().join("config.yaml");
    write_config_emitting_info_and_warn(&config_path, archive_dir.path(), delete_dir.path());

    neatnik()
        .env_remove("RUST_LOG")
        .args(["run", "--config"])
        .arg(&config_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("\"level\":\"WARN\""))
        .stdout(predicate::str::contains("safety brake triggered"))
        .stdout(predicate::str::contains("\"level\":\"INFO\"").not())
        .stderr(predicate::str::contains("archived 1"));
}

#[test]
fn run_honors_an_explicit_rust_log_level_over_the_default() {
    let config_dir = tempdir().unwrap();
    let archive_dir = tempdir().unwrap();
    let delete_dir = tempdir().unwrap();
    let config_path = config_dir.path().join("config.yaml");
    write_config_emitting_info_and_warn(&config_path, archive_dir.path(), delete_dir.path());

    neatnik()
        .env("RUST_LOG", "error")
        .args(["run", "--config"])
        .arg(&config_path)
        .assert()
        .success()
        .stdout(predicate::str::is_empty());
}

#[test]
fn run_executes_the_full_pipeline_in_one_pass() {
    let source_dir = tempdir().unwrap();
    let dest_dir = tempdir().unwrap();
    let log_file = source_dir.path().join("app.log");
    fs::write(&log_file, b"hello").unwrap();
    set_old_mtime(&log_file);

    let config_path = source_dir.path().join("config.yaml");
    write_job_config(&config_path, source_dir.path(), dest_dir.path());

    neatnik()
        .args(["run", "--config"])
        .arg(&config_path)
        .assert()
        .success();

    assert!(
        !log_file.exists(),
        "the file should have been archived, relocated and deleted"
    );
}

#[test]
fn run_accepts_a_now_override_in_rfc3339_format() {
    let source_dir = tempdir().unwrap();
    let dest_dir = tempdir().unwrap();
    let config_path = source_dir.path().join("config.yaml");
    write_job_config(&config_path, source_dir.path(), dest_dir.path());

    neatnik()
        .args(["run", "--config"])
        .arg(&config_path)
        .args(["--now", "2027-01-01T00:00:00Z"])
        .arg("--dry-run")
        .assert()
        .success();
}

#[test]
fn run_rejects_an_invalid_now_value() {
    let source_dir = tempdir().unwrap();
    let dest_dir = tempdir().unwrap();
    let config_path = source_dir.path().join("config.yaml");
    write_job_config(&config_path, source_dir.path(), dest_dir.path());

    neatnik()
        .args(["run", "--config"])
        .arg(&config_path)
        .args(["--now", "not-a-date"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--now"));
}

#[test]
fn completions_generates_a_non_empty_script() {
    neatnik()
        .args(["completions", "bash"])
        .assert()
        .success()
        .stdout(predicate::str::contains("neatnik"));
}

#[test]
fn version_flag_prints_the_crate_version() {
    neatnik()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn welcome_guide_defaults_to_english() {
    neatnik()
        .env_remove("LANG")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .assert()
        .success()
        .stdout(predicate::str::contains("Getting started"));
}

#[test]
fn lang_flag_switches_the_welcome_guide_to_japanese() {
    neatnik()
        .arg("--lang")
        .arg("ja")
        .assert()
        .success()
        .stdout(predicate::str::contains("はじめに"));
}

#[test]
fn lang_env_var_switches_the_welcome_guide_to_japanese() {
    neatnik()
        .env("LANG", "ja_JP.UTF-8")
        .assert()
        .success()
        .stdout(predicate::str::contains("はじめに"));
}

#[test]
fn lang_flag_localizes_subcommand_help_text() {
    neatnik()
        .args(["--lang", "ja", "run", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("ジョブを実行する"));
}

#[test]
fn lang_flag_rejects_unsupported_values() {
    neatnik()
        .args(["--lang", "fr"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("fr"));
}

#[test]
fn validate_missing_config_message_is_localized() {
    let dir = tempdir().unwrap();
    let missing = dir.path().join("no-such-config.yaml");

    neatnik()
        .args(["--lang", "ja", "validate", "--config"])
        .arg(&missing)
        .assert()
        .failure()
        .stderr(predicate::str::contains("neatnik init"));
}
