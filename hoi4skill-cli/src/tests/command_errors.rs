use super::*;
use crate::error::CliError;

#[test]
fn command_errors_keep_read_paths_until_the_cli_boundary() {
    let missing = unique_temp_dir("missing-ambiguity").join("中文 report.json");
    let args = vec![
        "--input".to_string(),
        missing.display().to_string(),
        "--answers".to_string(),
        "answers.json".to_string(),
    ];
    let err = cmd_answer_ambiguity(&args).unwrap_err();
    let EngineError::Read { path, message } = &err else {
        panic!("expected a read error, got {err:?}");
    };
    assert_eq!(path, &missing);
    assert!(!message.is_empty());
    let expected = format!("read {}: {message}", missing.display());
    assert_eq!(err.to_string(), expected);
    let mut argv = vec!["resolve-ambiguity".to_string()];
    argv.extend(args);
    assert_eq!(cli::run(argv), Err(CliError::Message(expected)));
}

#[test]
fn command_errors_keep_usage_and_execution_messages_distinct() {
    assert_eq!(
        cmd_focus_ideation_plan(&[]),
        Err(EngineError::Analysis("missing --text".to_string()))
    );
    for command in ["focus-ideation-plan", "focus-sketch"] {
        assert_eq!(
            cli::run(vec![command.to_string()]),
            Err(CliError::Message("missing --text".to_string()))
        );
        let flag = "--unregistered-option-for-command-error-check";
        assert_eq!(
            cli::run(vec![command.to_string(), flag.to_string()]),
            Err(CliError::Usage(format!("unknown option {flag}")))
        );
    }
}
