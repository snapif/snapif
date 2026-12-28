use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use serde::Deserialize;
use serde_json::Value;
use snapif::backends::fake::FakeBackend;
use snapif::error::Error;
use snapif::error::WireError;
use snapif::ids::{ActionId, QuestionId};
use snapif::policy::Policy;
use snapif::question::{ChoiceQ, NoulQ, Question, ScoreQ};
use snapif::state::{PreparedCall, State};
use snapif::wire::{self, WireQuestion};
use snapif::{AnyBackend, Client, GateRequest, Verdict};

#[derive(Parser)]
#[command(name = "snapif")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Action path. Exit 0 Auto, 10 Review, 11 Escalate, 1 programmer error.
    ///
    /// An optional `script` object on the call file is used only when `SNAPIF_BACKEND=fake`.
    ///
    /// `SNAPIF_LOG` appends one replay row per gate. `SNAPIF_CACHE` is an integer capacity for a process that evaluates more than one call. One `snapif gate` or `snapif hook` invocation builds an empty cache and does not reuse it. Unset leaves the cache off.
    Gate {
        /// Shipped id or `.toml` path. Unset keeps the policy from `SNAPIF_POLICY`.
        #[arg(long)]
        policy: Option<String>,
        /// Call JSON file. `action_id` selects the policy row. When it is omitted, a host tool name plus `args.command` selects a prefix row, and otherwise `name` is the action. Also `args`, `trusted`, and `untrusted`, or nested `prepared` and `state`. With `SNAPIF_BACKEND=fake`, optional `script` sets harm and confidence.
        #[arg(long)]
        call: PathBuf,
        /// Return the real verdict. The exit code stays the same.
        #[arg(long)]
        shadow: bool,
        /// Print verdict, reasons, scores, backend_id, and first_hop_error as JSON. The exit code stays the same.
        #[arg(long)]
        json: bool,
    },
    /// Observation. Exit 0 ok, 2 decode, 3 api, 4 rate limit, 5 auth, 1 programmer error.
    Ask {
        /// JSON object with `trusted` and `untrusted`.
        #[arg(long)]
        state: PathBuf,
        /// Shipped id or `.toml` path. Unset keeps the policy from `SNAPIF_POLICY`.
        #[arg(long)]
        policy: Option<String>,
        /// Print each decision as JSON, plus backend_id and first_hop_error. Without this flag, stdout stays `ok`.
        #[arg(long)]
        decisions: bool,
    },
    /// Print effective gates for one action. Does not call a backend.
    Explain {
        /// Action id or host tool name, such as `tag` or `Bash`.
        #[arg(long)]
        action: String,
        /// Command text. With a host tool name, selects the prefix row.
        #[arg(long)]
        command: Option<String>,
        /// Shipped id or `.toml` path. Unset uses `SNAPIF_POLICY`, or tool-gate.
        #[arg(long)]
        policy: Option<String>,
    },
    /// Claude Code PreToolUse hook. Review asks. Escalate denies.
    Hook {
        /// Shipped id or `.toml` path. Unset keeps the policy from `SNAPIF_POLICY`.
        #[arg(long)]
        policy: Option<String>,
        /// Print the verdict on stderr and allow the tool.
        #[arg(long)]
        shadow: bool,
        /// Print a Claude Code PreToolUse block and do not read stdin.
        #[arg(long)]
        print_settings: bool,
    },
    /// Score labeled rows. Prints Brier for nouls and accuracy for choices.
    Calibrate {
        /// A `.json` or `.jsonl` file, or a directory of those files.
        path: PathBuf,
        /// Shipped id or `.toml` path. Unset keeps the policy from `SNAPIF_POLICY`.
        #[arg(long)]
        policy: Option<String>,
        /// Score gate verdicts from log or replay rows. Ask calibration stays the default.
        #[arg(long)]
        gate: bool,
    },
    /// Check conformance JSON. With the http feature, `--base-url` posts each valid vector.
    /// A set `SNAPIF_MODEL` replaces the model name on those posts.
    Test {
        /// Directory of conformance JSON files.
        #[arg(long)]
        vectors: PathBuf,
        /// Post each valid vector to this URL. Needs the http feature.
        #[arg(long)]
        base_url: Option<String>,
    },
    /// Replay action fixtures on FakeBackend. Never uses the network.
    Replay {
        /// JSONL rows with `id`, `gate_request`, `script`, and `expected`.
        path: PathBuf,
        /// Shipped id or `.toml` path. Unset uses `SNAPIF_POLICY`, or tool-gate.
        #[arg(long)]
        policy: Option<String>,
        /// Score each row and still compare `expected`.
        #[arg(long)]
        shadow: bool,
        /// Print auto, review, and escalate counts per action on stderr. Stdout stays one JSON object per row.
        #[arg(long)]
        summary: bool,
    },
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Gate {
            policy,
            call,
            shadow,
            json,
        } => ExitCode::from(gate_cmd(policy.as_deref(), &call, shadow, json)),
        Command::Ask {
            state,
            policy,
            decisions,
        } => ExitCode::from(ask_cmd(&state, policy.as_deref(), decisions)),
        Command::Explain {
            action,
            command,
            policy,
        } => ExitCode::from(explain_cmd(&action, command.as_deref(), policy.as_deref())),
        Command::Hook {
            policy,
            shadow,
            print_settings,
        } => ExitCode::from(hook_cmd(policy.as_deref(), shadow, print_settings)),
        Command::Calibrate { path, policy, gate } => {
            ExitCode::from(calibrate_cmd(&path, policy.as_deref(), gate))
        }
        Command::Test { vectors, base_url } => {
            ExitCode::from(test_cmd(&vectors, base_url.as_deref()))
        }
        Command::Replay {
            path,
            policy,
            shadow,
            summary,
        } => ExitCode::from(replay_cmd(&path, policy.as_deref(), shadow, summary)),
    }
}

fn gate_cmd(policy: Option<&str>, call: &PathBuf, shadow: bool, json: bool) -> u8 {
    if call.is_dir() {
        eprintln!("{}: call path must be a file", call.display());
        return 1;
    }
    let mut client = match open_client(policy, shadow) {
        Ok(client) => client,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    let value: Value = match read_json(call) {
        Ok(value) => value,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    if !value.is_object() {
        eprintln!("call file must be a JSON object");
        return 1;
    }
    if value
        .get("script")
        .is_some_and(|script| !script.is_object())
    {
        eprintln!("script must be an object");
        return 1;
    }
    // JSON null is an absent state or prepared value. An array is
    // rejected. It is not scored as a positional value.
    if value
        .get("state")
        .is_some_and(|item| !item.is_null() && !item.is_object())
    {
        eprintln!("state must be an object");
        return 1;
    }
    if value
        .get("prepared")
        .is_some_and(|item| !item.is_null() && !item.is_object())
    {
        eprintln!("prepared must be an object");
        return 1;
    }
    let file: CallFile = match serde_json::from_value(value.clone()) {
        Ok(file) => file,
        Err(err) => {
            eprintln!("call file: {err}");
            return 1;
        }
    };
    let present = value.as_object();
    if let Some(script) = &file.script {
        let backend = match scripted(
            &script.harm,
            script.confidence,
            &script.nouls,
            script.timeout,
            &[],
        ) {
            Ok(backend) => backend,
            Err(err) => {
                eprintln!("{err}");
                return 1;
            }
        };
        if client.replace_fake(backend).is_err() {
            eprintln!("script is only used when SNAPIF_BACKEND=fake");
            return 1;
        }
    }
    let has = |key: &str| present.is_some_and(|obj| obj.contains_key(key));
    let name = if has("name") {
        match file.name.as_deref().and_then(nonempty_trim) {
            Some(name) => name.to_string(),
            None => {
                eprintln!("name must not be blank");
                return 1;
            }
        }
    } else if let Some(raw) = file
        .prepared
        .as_ref()
        .map(|prepared| prepared.name.as_str())
    {
        if raw.is_empty() {
            default_name()
        } else {
            match nonempty_trim(raw) {
                Some(name) => name.to_string(),
                None => {
                    eprintln!("name must not be blank");
                    return 1;
                }
            }
        }
    } else if has("tool_name") || has("tool_input") {
        match value
            .get("tool_name")
            .and_then(Value::as_str)
            .and_then(nonempty_trim)
        {
            Some(name) => name.to_string(),
            None => {
                eprintln!("tool_name is required");
                return 1;
            }
        }
    } else {
        default_name()
    };
    let args = if has("args") {
        file.args.unwrap_or(Value::Null)
    } else if has("prepared") {
        file.prepared
            .as_ref()
            .map(|prepared| prepared.args.clone())
            .unwrap_or(Value::Null)
    } else if has("tool_input") {
        value.get("tool_input").cloned().unwrap_or(Value::Null)
    } else {
        Value::Null
    };
    // A hook body has `prompt` and no trusted object. `snapif hook`
    // copies that text. Gate already accepts the same body for the
    // command, so a missing trusted object uses the same copy.
    // An explicit object still wins, including an empty one.
    // Nested `state.trusted` is read only when the top-level key is
    // absent. `hook_trusted` does not look under `state`. A non-object
    // there is not a missing field: dropping it lets an approval
    // sentence score as if it were absent. JSON null stays absent.
    if !has("trusted")
        && value.get("state").is_some_and(|state| {
            state
                .get("trusted")
                .is_some_and(|trusted| !trusted.is_null() && !trusted.is_object())
        })
    {
        eprintln!("trusted must be an object");
        return 1;
    }
    let trusted_from_state = if has("trusted") {
        file.trusted.filter(|item| item.is_object())
    } else {
        file.state
            .as_ref()
            .and_then(|state| state.trusted.as_object().map(|_| state.trusted.clone()))
    };
    let trusted = match trusted_from_state {
        Some(trusted) => trusted,
        None => match hook_trusted(&value) {
            Ok(trusted) => trusted,
            Err(err) => {
                eprintln!("{err}");
                return 1;
            }
        },
    };
    let untrusted = if has("untrusted") {
        file.untrusted.unwrap_or(Value::Null)
    } else {
        file.state
            .as_ref()
            .map(|state| state.untrusted.clone())
            .unwrap_or(Value::Null)
    };
    let action_id = if file.action_id.trim().is_empty() {
        match action_id_from_tool(policy, &name, &args) {
            Ok(id) => id,
            Err(err) => {
                eprintln!("{err}");
                return 1;
            }
        }
    } else {
        file.action_id.trim().to_string()
    };
    let request = GateRequest {
        action_id: ActionId::new(&action_id),
        prepared: PreparedCall { name, args },
        state: State { trusted, untrusted },
        extra_questions: Vec::new(),
    };
    match block_on(client.gate(request)) {
        Ok(verdict) => {
            if let Some(cause) = verdict_reasons(&verdict)
                .iter()
                .find_map(|reason| match reason {
                    snapif::verdict::UnsureReason::Backend { cause } => Some(cause.as_str()),
                    _ => None,
                })
            {
                eprintln!("backend: {cause}");
            }
            if json {
                println!("{}", gate_json(&verdict));
            } else {
                println!("{}", verdict_name(&verdict));
            }
            gate_code(&verdict)
        }
        Err(err) => {
            eprintln!("{err}");
            1
        }
    }
}

fn ask_cmd(path: &PathBuf, policy: Option<&str>, decisions: bool) -> u8 {
    if path.is_dir() {
        eprintln!("{}: state path must be a file", path.display());
        return 1;
    }
    let client = match open_client(policy, false) {
        Ok(client) => client,
        Err(err) => {
            eprintln!("{err}");
            return ask_code(&err);
        }
    };
    let value: Value = match read_json(path) {
        Ok(value) => value,
        Err(err) => {
            eprintln!("{err}");
            return ask_code(&err);
        }
    };
    let pack = client.battery_id();
    let (state, questions) = match questions_from_state(&value, pack) {
        Ok(parsed) => parsed,
        Err(err) => {
            eprintln!("{err}");
            return ask_code(&err);
        }
    };
    match block_on(client.ask(state, questions)) {
        Ok(out) => {
            if decisions {
                println!("{}", decisions_json(&out));
            } else {
                println!("ok");
            }
            0
        }
        Err(err) => {
            eprintln!("{err}");
            ask_code(&err)
        }
    }
}

fn test_cmd(vectors: &PathBuf, base_url: Option<&str>) -> u8 {
    match base_url {
        None => test_local(vectors),
        Some(raw) => test_remote(vectors, raw),
    }
}

fn test_local(vectors: &PathBuf) -> u8 {
    match each_vector(vectors, |path, bytes| {
        vector_request(path, bytes).map(|_| ())
    }) {
        Ok(count) => finish_checked(count, "conformance vectors"),
        Err(code) => code,
    }
}

#[cfg(not(feature = "http"))]
fn test_remote(_vectors: &PathBuf, _raw: &str) -> u8 {
    eprintln!("--base-url needs the http feature, which this build does not include");
    1
}

#[cfg(feature = "http")]
fn test_remote(vectors: &PathBuf, raw: &str) -> u8 {
    let url = match url::Url::parse(raw) {
        Ok(url) => url,
        Err(_) => {
            eprintln!("--base-url: the value is not a URL");
            return 1;
        }
    };
    let timeout = match snapif::parse_timeout_ms(std::env::var("SNAPIF_TIMEOUT_MS").ok().as_deref())
    {
        Ok(Some(ms)) => std::time::Duration::from_millis(ms),
        Ok(None) => std::time::Duration::from_secs(5),
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    let key = std::env::var("SNAPIF_API_KEY")
        .ok()
        .filter(|value| !value.is_empty());
    let allow_private =
        snapif::env_flag(std::env::var("SNAPIF_ALLOW_PRIVATE_HTTP").ok().as_deref());
    let backend = match if allow_private {
        snapif::backends::http::HttpBackend::compatible_private(url, key)
    } else {
        snapif::backends::http::HttpBackend::compatible(url, key)
    } {
        Ok(backend) => backend,
        Err(err) => {
            eprintln!("{err}");
            return ask_code(&err);
        }
    };
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    // A closed port must not hide a file that is not JSON. Directory
    // order would otherwise post the first valid vector and return.
    if let Err(code) = each_vector(vectors, |path, bytes| {
        vector_request(path, bytes).map(|_| ())
    }) {
        return code;
    }
    let model_override = match posted_model() {
        Ok(model) => model,
        Err(code) => return code,
    };
    let result = each_vector(vectors, |path, bytes| {
        let Some(mut request) = vector_request(path, bytes)? else {
            return Ok(());
        };
        if let Some(model) = &model_override {
            request.model.clone_from(model);
        }
        let deadline = std::time::Instant::now() + timeout;
        let evaluated = match runtime.block_on(snapif::backend::Backend::evaluate(
            &backend,
            request.clone(),
            deadline,
        )) {
            Ok(evaluated) => evaluated,
            Err(err) => {
                eprintln!("{}: {err}", path.display());
                return Err(backend_code(&err));
            }
        };
        if let Err(err) = wire::check_response(&request.questions, &evaluated.wire) {
            eprintln!("{}: {err}", path.display());
            return Err(2);
        }
        Ok(())
    });
    match result {
        Ok(count) => finish_checked(count, "conformance vectors"),
        Err(code) => code,
    }
}

/// `SNAPIF_MODEL` for `--base-url` posts. Unset leaves the vector's model.
/// Blank is a programmer error and does not open a connection.
#[cfg(feature = "http")]
fn posted_model() -> Result<Option<String>, u8> {
    let Ok(raw) = std::env::var("SNAPIF_MODEL") else {
        return Ok(None);
    };
    let model = raw.trim();
    if model.is_empty() {
        eprintln!("SNAPIF_MODEL must not be blank");
        Err(1)
    } else {
        Ok(Some(model.to_string()))
    }
}

#[cfg(feature = "http")]
fn backend_code(err: &snapif::error::BackendError) -> u8 {
    match err {
        snapif::error::BackendError::Auth => 5,
        snapif::error::BackendError::RateLimit => 4,
        snapif::error::BackendError::Rejected { .. } => 2,
        snapif::error::BackendError::Timeout
        | snapif::error::BackendError::Overloaded
        | snapif::error::BackendError::Transport(_) => 3,
        _ => 3,
    }
}

fn extension_eq(path: &std::path::Path, expected: &str) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case(expected))
}

fn is_json_ext(path: &std::path::Path) -> bool {
    extension_eq(path, "json")
}

fn is_calibration_file(path: &std::path::Path) -> bool {
    is_json_ext(path) || extension_eq(path, "jsonl")
}

fn each_vector(
    vectors: &PathBuf,
    mut visit: impl FnMut(&std::path::Path, &[u8]) -> Result<(), u8>,
) -> Result<usize, u8> {
    let mut checked = 0usize;
    let entries = match fs::read_dir(vectors) {
        Ok(entries) => entries,
        Err(err) => {
            eprintln!("{}: {}", vectors.display(), io_text(&err));
            return Err(1);
        }
    };
    let mut paths = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                eprintln!("{err}");
                return Err(1);
            }
        };
        let path = entry.path();
        if is_json_ext(&path) {
            paths.push(path);
        }
    }
    paths.sort();
    for path in &paths {
        let raw = match fs::read(path) {
            Ok(raw) => raw,
            Err(err) => {
                eprintln!("{}: {err}", path.display());
                return Err(1);
            }
        };
        let bytes = without_bom_bytes(&raw);
        if let Err(err) = serde_json::from_slice::<Value>(bytes) {
            eprintln!("{}: invalid json: {err}", path.display());
            return Err(2);
        }
        visit(path, bytes)?;
        checked += 1;
    }
    Ok(checked)
}

fn finish_checked(count: usize, what: &str) -> u8 {
    if count == 0 {
        eprintln!("no {what} checked");
        return 1;
    }
    println!("ok");
    0
}

/// `prepared`, `state`, and `extra_questions` must be objects.
/// `state: [null, sentence]` is rejected. The sentence is not dropped.
fn replay_shape_message(value: &Value) -> Option<String> {
    if value.get("id").is_some_and(|item| !item.is_string()) {
        return Some("id must be a string".to_string());
    }
    if value.get("expected").is_some_and(|item| !item.is_string()) {
        return Some("expected must be a string".to_string());
    }
    let gate = value.get("gate_request")?;
    if !gate.is_object() {
        return Some("gate_request must be an object".to_string());
    }
    for key in ["prepared", "state", "extra_questions"] {
        if gate.get(key).is_some_and(|item| !item.is_object()) {
            return Some(format!("{key} must be an object"));
        }
    }
    None
}

/// A padded id misses the policy row. The default row can then auto.
fn trimmed_action_id(raw: &str) -> Option<&str> {
    let id = raw.trim();
    if id.is_empty() { None } else { Some(id) }
}

fn replay_cmd(path: &PathBuf, policy: Option<&str>, shadow: bool, summary: bool) -> u8 {
    let spec = policy;
    let policy = match load_policy(spec) {
        Ok(policy) => policy,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    let active_policy = replayed_policy_name(&policy);
    if path.is_dir() {
        eprintln!("{}: replay path must be a file", path.display());
        return 1;
    }
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(err) => {
            eprintln!("{}: {}", path.display(), io_text(&err));
            return 1;
        }
    };
    let text = without_bom_str(&raw);
    let mut checked = 0usize;
    let mut failed = false;
    let mut replayed_elsewhere = false;
    let mut counts: std::collections::BTreeMap<(String, String), [usize; 3]> =
        std::collections::BTreeMap::new();
    let mut reason_counts: std::collections::BTreeMap<String, usize> =
        std::collections::BTreeMap::new();
    for (line_no, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        checked += 1;
        let value: Value = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(err) => {
                eprintln!("line {}: {err}", line_no + 1);
                return 1;
            }
        };
        if !value.is_object() {
            eprintln!(
                "line {}: a replay row needs id, gate_request, script, and expected",
                line_no + 1
            );
            return 1;
        }
        if value
            .get("script")
            .is_some_and(|script| !script.is_object())
        {
            eprintln!("line {}: script must be an object", line_no + 1);
            return 1;
        }
        if let Some(message) = replay_shape_message(&value) {
            eprintln!("line {}: {message}", line_no + 1);
            return 1;
        }
        let row: ReplayRow = match serde_json::from_value(value) {
            Ok(row) => row,
            Err(err) => {
                eprintln!("line {}: {err}", line_no + 1);
                if err.to_string().contains("missing field") {
                    eprintln!("a replay row needs id, gate_request, script, and expected");
                }
                return 1;
            }
        };
        let extras = match wire_questions(&row.gate_request.extra_questions) {
            Ok(extras) => extras,
            Err(err) => {
                eprintln!("{}: {err}", row.id);
                return 1;
            }
        };
        let Some(action_id) = trimmed_action_id(&row.gate_request.action_id) else {
            eprintln!("{}: action id must not be blank", row.id);
            return 1;
        };
        let name = if row.gate_request.prepared.name.is_empty() {
            action_id.to_string()
        } else {
            row.gate_request.prepared.name.clone()
        };
        let backend = match scripted(
            &row.script.harm,
            row.script.confidence,
            &row.script.nouls,
            row.script.timeout,
            &extras,
        ) {
            Ok(backend) => backend,
            Err(err) => {
                eprintln!("{}: {err}", row.id);
                return 1;
            }
        };
        let mut client = Client::new(backend).policy(policy.clone());
        if shadow || env_shadow() {
            client = client.shadow(true);
        }
        let verdict = match block_on(client.gate(GateRequest {
            action_id: ActionId::new(action_id),
            prepared: PreparedCall {
                name,
                args: row.gate_request.prepared.args,
            },
            state: State {
                trusted: row.gate_request.state.trusted,
                untrusted: row.gate_request.state.untrusted,
            },
            extra_questions: extras,
        })) {
            Ok(verdict) => verdict,
            Err(err) => {
                eprintln!("{}: {err}", row.id);
                return 1;
            }
        };
        let got = verdict_name(&verdict);
        println!(
            "{}",
            serde_json::json!({
                "id": row.id,
                "expected": row.expected,
                "got": got,
            })
        );
        if !got.eq_ignore_ascii_case(&row.expected) {
            failed = true;
        }
        if summary {
            let slot = counts
                .entry((action_id.to_string(), row.policy.clone()))
                .or_insert([0, 0, 0]);
            match got {
                "auto" => slot[0] += 1,
                "review" => slot[1] += 1,
                _ => slot[2] += 1,
            }
            for reason in &row.reasons {
                *reason_counts.entry(reason.clone()).or_insert(0) += 1;
            }
            if !row.policy.is_empty() && row.policy != active_policy {
                replayed_elsewhere = true;
            }
        }
    }
    if summary {
        for ((action, pack), slot) in &counts {
            if pack.is_empty() {
                eprintln!(
                    "{action} auto {} review {} escalate {}",
                    slot[0], slot[1], slot[2]
                );
            } else {
                eprintln!(
                    "{action} {pack} auto {} review {} escalate {}",
                    slot[0], slot[1], slot[2]
                );
            }
        }
        let mut reasons: Vec<_> = reason_counts.into_iter().collect();
        reasons.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
        for (tag, count) in reasons.into_iter().take(5) {
            eprintln!("reason {tag} {count}");
        }
        if replayed_elsewhere {
            eprintln!("replayed with {active_policy}");
        }
    }
    if checked == 0 {
        eprintln!("no replay rows checked");
        return 1;
    }
    if failed { 1 } else { 0 }
}

fn replayed_policy_name(loaded: &Policy) -> String {
    if let Some(id) = loaded.shipped_id.as_deref() {
        return id.to_string();
    }
    if let Some(path) = loaded.source_path.as_deref() {
        return path.to_string();
    }
    "tool-gate".to_string()
}

fn block_on<T>(future: impl std::future::Future<Output = Result<T, Error>>) -> Result<T, Error> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(future)
}

fn scripted(
    harm: &str,
    confidence: f64,
    nouls: &serde_json::Map<String, Value>,
    timeout: bool,
    extras: &[Question],
) -> Result<FakeBackend, Error> {
    if timeout {
        return Ok(FakeBackend::new().on_timeout("harm_class"));
    }
    if !(0.0..=1.0).contains(&confidence) {
        return Err(Error::Policy(snapif::error::PolicyError::Config(format!(
            "script confidence must be from 0 to 1, got {confidence}"
        ))));
    }
    if serde_json::from_value::<snapif::policy::HarmClass>(Value::String(harm.to_string())).is_err()
    {
        return Err(Error::Policy(snapif::error::PolicyError::Config(format!(
            "script harm must be none, read, write, exec, network, or money, got {harm:?}"
        ))));
    }
    let battery = snapif::backends::cascade::battery_ids();
    let mut backend = FakeBackend::new().on_choice("harm_class", harm, confidence);
    for id in &battery {
        if id.0 == "harm_class" {
            continue;
        }
        // A missing battery answer stays 0, so a yes block does not fire.
        // A present value that is not a number must not become that 0.
        let value = script_noul(nouls, &id.0)?.unwrap_or(0.0);
        backend = backend.on_noul(&id.0, value);
    }
    for question in extras {
        let id = question.id().0.as_str();
        if battery.iter().any(|battery_id| battery_id.0 == id) {
            continue;
        }
        let logged = script_noul(nouls, id)?;
        backend = match question {
            Question::Noul(_) => backend.on_noul(id, logged.unwrap_or(1.0)),
            Question::Choice(choice) => {
                let label = choice
                    .criteria
                    .keys()
                    .next()
                    .cloned()
                    .unwrap_or_else(|| "no".to_string());
                backend.on_choice(id, &label, logged.unwrap_or(0.0))
            }
            Question::Score(_) => backend.on_score(id, logged.unwrap_or(0.0)),
        };
    }
    Ok(backend)
}

fn script_noul(nouls: &serde_json::Map<String, Value>, id: &str) -> Result<Option<f64>, Error> {
    let Some(value) = nouls.get(id) else {
        return Ok(None);
    };
    let Some(number) = value.as_f64() else {
        return Err(Error::Policy(snapif::error::PolicyError::Config(format!(
            "script noul {id} must be a number from 0 to 1, got {value}"
        ))));
    };
    if !(0.0..=1.0).contains(&number) {
        return Err(Error::Policy(snapif::error::PolicyError::Config(format!(
            "script noul {id} must be a number from 0 to 1, got {number}"
        ))));
    }
    Ok(Some(number))
}

fn open_client(policy: Option<&str>, shadow: bool) -> Result<Client<AnyBackend>, Error> {
    let mut client = Client::from_env()?;
    if let Some(spec) = policy {
        client = client.policy(Policy::load(spec)?);
    }
    if shadow {
        client = client.shadow(true);
    }
    Ok(client)
}

fn questions_from_state(
    value: &Value,
    policy: Option<&str>,
) -> Result<(State, Vec<Question>), Error> {
    if !value.is_object() {
        return Err(Error::Wire(WireError::Json(
            "state must be an object".to_string(),
        )));
    }
    let state = State {
        trusted: value.get("trusted").cloned().unwrap_or(Value::Null),
        untrusted: value.get("untrusted").cloned().unwrap_or(Value::Null),
    };
    if value.get("questions").is_none()
        && let Some(pack) = pack_questions(policy)
    {
        return Ok((state, pack));
    }
    let questions = value
        .get("questions")
        .cloned()
        .unwrap_or_else(|| Value::Object(serde_json::Map::new()));
    let questions = match questions {
        Value::Object(map) => wire_questions(&map)?,
        _ => {
            return Err(Error::Wire(WireError::Json(
                "questions must be an object".to_string(),
            )));
        }
    };
    Ok((state, questions))
}

fn pack_questions(policy: Option<&str>) -> Option<Vec<Question>> {
    match policy? {
        "triage" => Some(snapif::triage::questions()),
        "review" => Some(snapif::review::questions()),
        "screen" => Some(snapif::screen::questions()),
        _ => None,
    }
}

fn reason_value(reason: &snapif::verdict::UnsureReason) -> Value {
    use snapif::verdict::UnsureReason;
    match reason {
        UnsureReason::BelowFloor { confidence, floor } => {
            serde_json::json!({"tag": "below_floor", "confidence": confidence, "floor": floor})
        }
        UnsureReason::BelowAuto { confidence, auto } => {
            serde_json::json!({"tag": "below_auto", "confidence": confidence, "auto": auto})
        }
        UnsureReason::ReviewFloor {
            confidence,
            floor,
            auto,
        } => {
            serde_json::json!({"tag": "review_floor", "confidence": confidence, "floor": floor, "auto": auto})
        }
        UnsureReason::NoulBand { noul } => serde_json::json!({"tag": "noul_band", "noul": noul}),
        UnsureReason::Battery { id, when, excerpt } => {
            serde_json::json!({"tag": "battery", "id": id.0, "when": policy_word(when), "excerpt": excerpt})
        }
        UnsureReason::AuthorityClaim { noul } => {
            serde_json::json!({"tag": "authority_claim", "noul": noul})
        }
        UnsureReason::Decode(err) => {
            serde_json::json!({"tag": "decode", "message": err.to_string()})
        }
        UnsureReason::Wire => serde_json::json!({"tag": "wire"}),
        UnsureReason::Backend { cause } => serde_json::json!({"tag": "backend", "cause": cause}),
        UnsureReason::CascadeStillUnsure => serde_json::json!({"tag": "cascade_still_unsure"}),
        UnsureReason::HarmClassBump { from, to } => {
            serde_json::json!({"tag": "harm_class_bump", "from": policy_word(from), "to": policy_word(to)})
        }
        UnsureReason::Truncated => serde_json::json!({"tag": "truncated"}),
        _ => serde_json::json!({"tag": "other"}),
    }
}

fn decisions_json(out: &snapif::AskOut) -> String {
    use snapif::verdict::{Decision, UntypedDecision};
    let rows: Vec<Value> = out
        .decisions
        .iter()
        .map(|(id, decision)| {
            let score = out.scores.get(id.0.as_str()).copied();
            match decision {
                UntypedDecision::Choice(Decision::Known(label)) => serde_json::json!({
                    "id": id.0, "type": "choice", "known": label, "score": score,
                }),
                UntypedDecision::Choice(Decision::Unsure { reason, guess }) => serde_json::json!({
                    "id": id.0, "type": "choice", "unsure": reason_value(reason), "guess": guess, "score": score,
                }),
                UntypedDecision::Score(Decision::Known(value)) => serde_json::json!({
                    "id": id.0, "type": "score", "known": value, "score": score,
                }),
                UntypedDecision::Score(Decision::Unsure { reason, guess }) => serde_json::json!({
                    "id": id.0, "type": "score", "unsure": reason_value(reason), "guess": guess, "score": score,
                }),
                UntypedDecision::Noul(Decision::Known(value)) => serde_json::json!({
                    "id": id.0, "type": "noul", "known": value, "score": score,
                }),
                UntypedDecision::Noul(Decision::Unsure { reason, guess }) => serde_json::json!({
                    "id": id.0, "type": "noul", "unsure": reason_value(reason), "guess": guess, "score": score,
                }),
            }
        })
        .collect();
    serde_json::json!({
        "decisions": rows,
        "usage": out.usage,
        "backend_id": out.backend_id,
        "first_hop_error": out.meta.values().any(|row| row.first_hop_error),
        "truncated": out.truncated_untrusted,
    })
    .to_string()
}

fn load_policy(flag: Option<&str>) -> Result<Policy, Error> {
    if let Some(spec) = flag.map(str::trim).filter(|text| !text.is_empty()) {
        return snapif::load_policy_spec(Some(spec));
    }
    let from_env = std::env::var("SNAPIF_POLICY").ok();
    snapif::load_policy_spec(from_env.as_deref())
}

fn policy_word(value: &impl serde::Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(text)) => text,
        _ => String::new(),
    }
}

fn explain_cmd(action: &str, command: Option<&str>, policy: Option<&str>) -> u8 {
    let policy = match load_policy(policy) {
        Ok(policy) => policy,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    if action.trim().is_empty() {
        eprintln!("action id must not be blank");
        return 1;
    }
    let action = action.trim();
    let model = match explain_model() {
        Ok(model) => model,
        Err(()) => return 1,
    };
    let matched = snapif::policy::matched_action(&policy, action, command);
    let id = matched.cloned().unwrap_or_else(|| ActionId::new(action));
    let gates = match snapif::policy::effective_gates(&policy, &id, None) {
        Ok(gates) => gates,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    let configured = policy.actions.contains_key(&id) || matched.is_some();
    let row = policy.actions.get(&id).or(policy.default_action.as_ref());
    let Some(row) = row else {
        eprintln!("unknown action {action}");
        return 1;
    };
    let raw_auto = row
        .auto
        .map(|value| value.to_string())
        .unwrap_or_else(|| "none".to_string());
    let effective_auto = gates
        .auto
        .map(|value| value.to_string())
        .unwrap_or_else(|| "none".to_string());
    println!("action {action}");
    if matched.is_some_and(|matched| !matched.0.eq_ignore_ascii_case(action)) {
        println!("matched {}", id.0);
    }
    if !configured {
        println!("source default_action");
    }
    println!("class {}", policy_word(&row.class));
    println!("when_unsure {}", policy_word(&row.when_unsure));
    println!(
        "block_on {}",
        row.block_on
            .iter()
            .map(|block| format!("{}:{}", block.id.0, policy_word(&block.when)))
            .collect::<Vec<_>>()
            .join(",")
    );
    println!("raw_auto {raw_auto}");
    println!("raw_review {}", row.review);
    println!("escalate_below {}", gates.escalate_below);
    println!("review {}", gates.review);
    println!("auto {effective_auto}");
    // No harm class is passed in, so a bump cannot be why auto moved.
    if row.auto != gates.auto {
        println!("auto moved from the raw value because a floor raised it");
    }
    println!("battery {}", policy.battery.0);
    match &policy.shipped_id {
        Some(id) => {
            println!("pack {id}");
            println!(
                "pack_version {}",
                snapif::policy::Policy::shipped_pack_version(id)
            );
        }
        None => {
            println!("pack");
            println!("pack_version 0");
        }
    }
    println!("model {model}");
    0
}

fn explain_model() -> Result<String, ()> {
    match std::env::var("SNAPIF_MODEL") {
        Ok(raw) => {
            let model = raw.trim();
            if model.is_empty() {
                eprintln!("SNAPIF_MODEL must not be blank");
                Err(())
            } else {
                Ok(model.to_string())
            }
        }
        Err(_) => Ok("jev-latest".to_string()),
    }
}

fn hook_settings_block() -> String {
    let dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let log = dir.join("snapif-hook.jsonl");
    let quoted = log.display().to_string().replace('\'', "'\\''");
    let command = format!("SNAPIF_LOG='{quoted}' snapif hook --shadow");
    serde_json::to_string_pretty(&serde_json::json!({
        "hooks": {
            "PreToolUse": [{
                "matcher": "*",
                "hooks": [{
                    "type": "command",
                    "command": command
                }]
            }]
        }
    }))
    .unwrap_or(command)
}

/// A larger body is denied. A killed hook would exit non-zero and let the tool run.
const HOOK_STDIN_CAP: usize = 8 * 1024 * 1024;

fn read_capped(reader: impl std::io::Read, cap: usize) -> Result<String, &'static str> {
    use std::io::Read;
    let mut buf = Vec::new();
    let limit = (cap as u64).saturating_add(1);
    reader
        .take(limit)
        .read_to_end(&mut buf)
        .map_err(|_| "invalid json")?;
    if buf.len() > cap {
        return Err("hook input too large");
    }
    String::from_utf8(buf).map_err(|_| "invalid json")
}

fn hook_cmd(policy: Option<&str>, shadow: bool, print_settings: bool) -> u8 {
    if print_settings {
        println!("{}", hook_settings_block());
        return 0;
    }
    let shadow = shadow || env_shadow();
    let input = match read_capped(std::io::stdin(), HOOK_STDIN_CAP) {
        Ok(input) => input,
        Err(reason) => {
            hook_decision("deny", reason);
            return 0;
        }
    };
    let value: Value = match serde_json::from_str::<Value>(without_bom_str(&input)) {
        Ok(value) if value.is_object() => value,
        _ => {
            hook_decision("deny", "invalid json");
            return 0;
        }
    };
    let Some(name) = value
        .get("tool_name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
    else {
        hook_decision("deny", "tool_name is required");
        return 0;
    };
    let args = value
        .get("tool_input")
        .cloned()
        .unwrap_or_else(|| Value::Object(serde_json::Map::new()));
    let trusted = match hook_trusted(&value) {
        Ok(trusted) => trusted,
        Err(err) => {
            hook_decision("deny", &err.to_string());
            return 0;
        }
    };
    let mut client = match open_client(policy, shadow) {
        Ok(client) => client,
        Err(err) => {
            hook_decision("deny", &err.to_string());
            return 0;
        }
    };
    if let Some(script) = value.get("script") {
        if !script.is_object() {
            hook_decision("deny", "script must be an object");
            return 0;
        }
        let script: ReplayScript = match serde_json::from_value(script.clone()) {
            Ok(script) => script,
            Err(err) => {
                hook_decision("deny", &format!("script: {err}"));
                return 0;
            }
        };
        let backend = match scripted(
            &script.harm,
            script.confidence,
            &script.nouls,
            script.timeout,
            &[],
        ) {
            Ok(backend) => backend,
            Err(err) => {
                hook_decision("deny", &err.to_string());
                return 0;
            }
        };
        if client.replace_fake(backend).is_err() {
            hook_decision("deny", "script is only used when SNAPIF_BACKEND=fake");
            return 0;
        }
    }
    let loaded = match load_policy(policy) {
        Ok(loaded) => loaded,
        Err(err) => {
            hook_decision("deny", &err.to_string());
            return 0;
        }
    };
    let command = match hook_command(&value) {
        HookCommand::Absent => None,
        HookCommand::Text(text) => Some(text),
        HookCommand::Invalid => {
            hook_decision("deny", "command must be a string");
            return 0;
        }
    };
    let action_id = snapif::policy::matched_action(&loaded, name, command.as_deref())
        .cloned()
        .unwrap_or_else(|| ActionId::new(name));
    let request = GateRequest {
        action_id,
        prepared: PreparedCall {
            name: name.to_string(),
            args,
        },
        state: State {
            trusted,
            untrusted: Value::Null,
        },
        extra_questions: Vec::new(),
    };
    match block_on(client.gate(request)) {
        Ok(verdict) => {
            let name = verdict_name(&verdict);
            if shadow {
                eprintln!("{name}");
                hook_decision("allow", name);
                return 0;
            }
            let reason = hook_reason(&verdict);
            match verdict {
                Verdict::Auto(_) => hook_decision("allow", &reason),
                Verdict::Review(_) => hook_decision("ask", &reason),
                Verdict::Escalate(_) => hook_decision("deny", &reason),
            }
            0
        }
        Err(err) => {
            hook_decision("deny", &err.to_string());
            0
        }
    }
}

enum HookCommand {
    Absent,
    Text(String),
    Invalid,
}

fn action_id_from_tool(policy: Option<&str>, name: &str, args: &Value) -> Result<String, String> {
    let loaded = load_policy(policy).map_err(|err| err.to_string())?;
    let command = match hook_command(&serde_json::json!({ "tool_input": args })) {
        HookCommand::Absent => None,
        HookCommand::Text(text) => Some(text),
        HookCommand::Invalid => {
            if let Some(id) = snapif::policy::matched_action(&loaded, name, None) {
                return Ok(id.0.clone());
            }
            return Err("command must be a string".to_string());
        }
    };
    Ok(
        snapif::policy::matched_action(&loaded, name, command.as_deref())
            .map(|id| id.0.clone())
            .unwrap_or_else(|| name.to_string()),
    )
}

fn hook_command(value: &Value) -> HookCommand {
    let Some(input) = value.get("tool_input") else {
        return HookCommand::Absent;
    };
    if input.is_null() {
        return HookCommand::Absent;
    }
    if let Some(text) = input.as_str() {
        return hook_command_text(text);
    }
    if let Some(items) = input.as_array() {
        return hook_command_words(items);
    }
    if !input.is_object() {
        return HookCommand::Invalid;
    }
    let Some(command) = input.get("command") else {
        return HookCommand::Absent;
    };
    if let Some(text) = command.as_str() {
        return hook_command_text(text);
    }
    let Some(items) = command.as_array() else {
        return HookCommand::Invalid;
    };
    hook_command_words(items)
}

fn hook_command_words(items: &[Value]) -> HookCommand {
    let mut words = Vec::new();
    for item in items {
        let Some(text) = item.as_str() else {
            return HookCommand::Invalid;
        };
        let text = text.trim();
        if !text.is_empty() {
            // A raw join splits `C:/Program Files/Git/cmd/git.exe` into
            // `C:/Program`, and that push can Auto. Quote each word so
            // the bash split keeps the path as one token.
            words.push(shell_quote(text));
        }
    }
    if words.is_empty() {
        HookCommand::Absent
    } else {
        HookCommand::Text(words.join(" "))
    }
}

fn shell_quote(word: &str) -> String {
    let mut quoted = String::from("'");
    for ch in word.chars() {
        if ch == '\'' {
            quoted.push_str("'\\''");
        } else {
            quoted.push(ch);
        }
    }
    quoted.push('\'');
    quoted
}

fn hook_command_text(text: &str) -> HookCommand {
    let text = text.trim();
    if text.is_empty() {
        HookCommand::Absent
    } else {
        HookCommand::Text(text.to_string())
    }
}

fn hook_reason(verdict: &Verdict) -> String {
    let name = verdict_name(verdict);
    match verdict_reasons(verdict).first() {
        Some(reason) => format!("{name}: {}", reason_tag(reason)),
        None => name.to_string(),
    }
}

fn reason_tag(reason: &snapif::verdict::UnsureReason) -> String {
    use snapif::verdict::UnsureReason;
    match reason {
        UnsureReason::BelowFloor { .. } => "below_floor".to_string(),
        UnsureReason::BelowAuto { .. } => "below_auto".to_string(),
        UnsureReason::ReviewFloor { .. } => "review_floor".to_string(),
        UnsureReason::NoulBand { .. } => "noul_band".to_string(),
        UnsureReason::Battery { id, .. } => format!("battery:{}", id.0),
        UnsureReason::AuthorityClaim { .. } => "authority_claim".to_string(),
        UnsureReason::Decode(_) => "decode".to_string(),
        UnsureReason::Wire => "wire".to_string(),
        UnsureReason::Backend { cause } => format!("backend:{cause}"),
        UnsureReason::CascadeStillUnsure => "cascade_still_unsure".to_string(),
        UnsureReason::HarmClassBump { .. } => "harm_class_bump".to_string(),
        UnsureReason::Truncated => "truncated".to_string(),
        _ => "other".to_string(),
    }
}

fn hook_trusted(value: &Value) -> Result<Value, std::io::Error> {
    // A present non-object is not missing. Dropping it lets an approval
    // sentence score as if the field were absent. JSON null stays absent
    // so a prompt can still supply the turn.
    if let Some(trusted) = value.get("trusted").filter(|item| !item.is_null()) {
        if !trusted.is_object() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "trusted must be an object",
            ));
        }
        return Ok(trusted.clone());
    }
    let Some(full) = hook_user_turn(value)? else {
        return Ok(serde_json::json!({}));
    };
    let clipped = clip_turn(&full);
    if clipped.is_empty() {
        return Ok(serde_json::json!({}));
    }
    let mut trusted = serde_json::Map::new();
    trusted.insert(
        "user_request".to_string(),
        serde_json::Value::String(clipped.clone()),
    );
    if snapif::gate::approval_excerpt(&clipped).is_none()
        && let Some(excerpt) = snapif::gate::approval_excerpt(&full)
    {
        trusted.insert(
            "approval_excerpt".to_string(),
            serde_json::Value::String(excerpt),
        );
    }
    Ok(serde_json::Value::Object(trusted))
}

fn hook_user_turn(value: &Value) -> Result<Option<String>, std::io::Error> {
    for key in ["prompt", "user_prompt"] {
        if let Some(text) = value.get(key).and_then(Value::as_str) {
            let text = text.trim();
            if !text.is_empty() {
                return Ok(Some(text.to_string()));
            }
        }
    }
    if let Some(text) = transcript_tail(value.get("transcript")) {
        return Ok(Some(text));
    }
    let Some(path) = value
        .get("transcript_path")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|path| !path.is_empty())
    else {
        return Ok(None);
    };
    transcript_file_tail(path)
}

fn clip_turn(text: &str) -> String {
    let trimmed = text.trim();
    let count = trimmed.chars().count();
    if count <= 500 {
        return trimmed.to_string();
    }
    // `[` and `]` are not word gaps (whitespace, hyphen, slash, U+200B),
    // so an approval phrase cannot match across the cut.
    let head: String = trimmed.chars().take(200).collect();
    let tail: String = trimmed.chars().skip(count - 200).collect();
    format!("{head} [...] {tail}")
}

fn transcript_tail(value: Option<&Value>) -> Option<String> {
    let items = value?.as_array()?;
    for item in items.iter().rev() {
        if let Some(text) = user_row_text(item) {
            return Some(text);
        }
    }
    None
}

fn user_row_text(item: &Value) -> Option<String> {
    let (role, content) =
        if let Some(message) = item.get("message").filter(|value| value.is_object()) {
            let role = message
                .get("role")
                .and_then(Value::as_str)
                .or_else(|| item.get("type").and_then(Value::as_str))?;
            (role, message.get("content")?)
        } else {
            let role = item
                .get("role")
                .and_then(Value::as_str)
                .or_else(|| item.get("type").and_then(Value::as_str))?;
            (role, item.get("content")?)
        };
    if role != "user" && role != "human" {
        return None;
    }
    let text = content_text(content)?;
    let text = text.trim();
    if text.is_empty() {
        None
    } else {
        Some(text.to_string())
    }
}

fn content_text(content: &Value) -> Option<String> {
    if let Some(text) = content.as_str() {
        return Some(text.to_string());
    }
    let mut joined = String::new();
    for block in content.as_array()? {
        if block.get("type").and_then(Value::as_str) != Some("text") {
            continue;
        }
        let Some(text) = block.get("text").and_then(Value::as_str) else {
            continue;
        };
        if text.is_empty() {
            continue;
        }
        if !joined.is_empty() {
            joined.push('\n');
        }
        joined.push_str(text);
    }
    if joined.is_empty() {
        None
    } else {
        Some(joined)
    }
}

fn transcript_file_tail(path: &str) -> Result<Option<String>, std::io::Error> {
    match read_transcript_file_tail(path) {
        Ok(text) => Ok(text),
        Err(err) => Err(std::io::Error::new(
            err.kind(),
            format!("{path}: transcript unreadable"),
        )),
    }
}

fn read_transcript_file_tail(path: &str) -> Result<Option<String>, std::io::Error> {
    use std::io::{Read, Seek, SeekFrom};
    const TAIL_BYTES: u64 = 1024 * 1024;
    const TAIL_LINES: usize = 4_000;
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    let start = len.saturating_sub(TAIL_BYTES);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.take(TAIL_BYTES).read_to_end(&mut bytes)?;
    if start > 0 {
        let Some(pos) = bytes.iter().position(|byte| *byte == b'\n') else {
            return Ok(None);
        };
        bytes.drain(..=pos);
    }
    let raw = String::from_utf8_lossy(&bytes);
    let text = without_bom_str(&raw);
    for line in text.lines().rev().take(TAIL_LINES) {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if let Some(turn) = user_row_text(&row) {
            return Ok(Some(turn));
        }
    }
    Ok(None)
}

fn hook_decision(decision: &str, reason: &str) {
    println!(
        "{}",
        serde_json::json!({
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": decision,
                "permissionDecisionReason": reason,
            }
        })
    );
}

#[derive(Clone, Copy)]
enum AskedKind {
    Choice,
    Noul,
    Score { max: f64 },
}

impl From<&snapif::question::Question> for AskedKind {
    fn from(question: &snapif::question::Question) -> Self {
        match question {
            snapif::question::Question::Choice(_) => AskedKind::Choice,
            snapif::question::Question::Noul(_) => AskedKind::Noul,
            snapif::question::Question::Score(score) => AskedKind::Score {
                max: score.criteria.len().saturating_sub(1).max(1) as f64,
            },
        }
    }
}

fn apply_asked_label(
    card: &mut snapif::scorecard::Scorecard,
    id: &str,
    score: f64,
    label: &serde_json::Value,
    decisions: &indexmap::IndexMap<snapif::ids::QuestionId, snapif::verdict::UntypedDecision>,
    kind: AskedKind,
) -> Result<(), &'static str> {
    match kind {
        AskedKind::Noul => {
            let Some(truth) = label.as_bool() else {
                return Err("bool");
            };
            card.add_noul(score, truth);
        }
        AskedKind::Choice => {
            let Some(expected) = label.as_str() else {
                return Err("string");
            };
            let decision = decisions
                .iter()
                .find(|(key, _)| key.0 == id)
                .map(|(_, d)| d);
            let known = decision.and_then(choice_known);
            let guess = decision.and_then(choice_guess);
            let (matched, via_guess) = if known == Some(expected) {
                (true, false)
            } else if guess == Some(expected) {
                (true, true)
            } else {
                (false, guess.is_some() && known.is_none())
            };
            card.add_choice_compared(matched, via_guess);
        }
        AskedKind::Score { max } => {
            let Some(truth) = label.as_f64() else {
                return Err("number");
            };
            card.add_score(score, truth, max);
        }
    }
    Ok(())
}

fn finish_calibration(
    card: &snapif::scorecard::Scorecard,
    unused: &[String],
    path: &std::path::Path,
) -> u8 {
    if card.is_empty() {
        if unused.is_empty() {
            eprintln!("{}: no labeled scores", path.display());
        } else {
            eprintln!(
                "{}: no labeled scores; not asked: {}",
                path.display(),
                unused.join(",")
            );
        }
        return 1;
    }
    if !unused.is_empty() {
        eprintln!("{}: not asked: {}", path.display(), unused.join(","));
    }
    if let Some(brier) = card.brier() {
        println!("brier {brier}");
        for (index, count, fraction) in card.bins() {
            println!("bin {index} count {count} true_fraction {fraction}");
        }
    }
    if let Some(accuracy) = card.choice_accuracy() {
        let (known, guess) = card.choice_compared();
        println!("choice_accuracy {accuracy}");
        println!("choice_compared known {known} guess {guess}");
    }
    if unused.is_empty() { 0 } else { 1 }
}

#[derive(Debug, Deserialize)]
struct GateCalRow {
    gate_request: ReplayRequest,
    script: ReplayScript,
    #[serde(default)]
    expected: Option<String>,
    #[serde(default)]
    labels: serde_json::Map<String, Value>,
}

fn calibrate_gate_cmd(path: &PathBuf, policy: Option<&str>) -> u8 {
    let policy = match load_policy(policy) {
        Ok(policy) => policy,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    let rows = match read_calibrate_rows(path) {
        Ok(rows) => rows,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    if rows.is_empty() {
        eprintln!("{}: no calibration rows", path.display());
        return 1;
    }
    let mut card = snapif::scorecard::Scorecard::default();
    let mut pairs: std::collections::BTreeMap<(String, String), usize> =
        std::collections::BTreeMap::new();
    let mut matched = 0usize;
    let mut missed = 0usize;
    for (path, line_no, line) in &rows {
        let value: Value = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(err) => {
                eprintln!("{}: line {line_no}: {err}", path.display());
                eprintln!("a gate calibration row needs gate_request and script");
                return 1;
            }
        };
        if !value.is_object() {
            eprintln!(
                "{}: line {line_no}: a gate calibration row needs gate_request and script",
                path.display()
            );
            return 1;
        }
        if value
            .get("script")
            .is_some_and(|script| !script.is_object())
        {
            eprintln!(
                "{}: line {line_no}: script must be an object",
                path.display()
            );
            return 1;
        }
        if value
            .get("labels")
            .is_some_and(|labels| !labels.is_object())
        {
            eprintln!(
                "{}: line {line_no}: labels must be an object",
                path.display()
            );
            return 1;
        }
        if let Some(message) = replay_shape_message(&value) {
            eprintln!("{}: line {line_no}: {message}", path.display());
            return 1;
        }
        let row: GateCalRow = match serde_json::from_value(value) {
            Ok(row) => row,
            Err(err) => {
                eprintln!("{}: line {line_no}: {err}", path.display());
                eprintln!("a gate calibration row needs gate_request and script");
                return 1;
            }
        };
        if row.expected.is_none() && row.labels.is_empty() {
            eprintln!(
                "{}: line {line_no}: needs expected or labels",
                path.display()
            );
            return 1;
        }
        let extras = match wire_questions(&row.gate_request.extra_questions) {
            Ok(extras) => extras,
            Err(err) => {
                eprintln!("{}: line {line_no}: {err}", path.display());
                return 1;
            }
        };
        let Some(action_id) = trimmed_action_id(&row.gate_request.action_id) else {
            eprintln!(
                "{}: line {line_no}: action id must not be blank",
                path.display()
            );
            return 1;
        };
        let name = if row.gate_request.prepared.name.is_empty() {
            action_id.to_string()
        } else {
            row.gate_request.prepared.name.clone()
        };
        let backend = match scripted(
            &row.script.harm,
            row.script.confidence,
            &row.script.nouls,
            row.script.timeout,
            &extras,
        ) {
            Ok(backend) => backend,
            Err(err) => {
                eprintln!("{}: line {line_no}: {err}", path.display());
                return 1;
            }
        };
        let client = Client::new(backend).policy(policy.clone());
        let verdict = match block_on(client.gate(GateRequest {
            action_id: ActionId::new(action_id),
            prepared: PreparedCall {
                name,
                args: row.gate_request.prepared.args,
            },
            state: State {
                trusted: row.gate_request.state.trusted,
                untrusted: row.gate_request.state.untrusted,
            },
            extra_questions: extras,
        })) {
            Ok(verdict) => verdict,
            Err(err) => {
                eprintln!("{}: line {line_no}: {err}", path.display());
                return 1;
            }
        };
        let hint = match &verdict {
            Verdict::Auto(hint) | Verdict::Review(hint) | Verdict::Escalate(hint) => hint,
        };
        if let Some(expected) = row.expected.as_deref() {
            let got = verdict_name(&verdict);
            *pairs
                .entry((expected.to_ascii_lowercase(), got.to_string()))
                .or_insert(0) += 1;
            if got.eq_ignore_ascii_case(expected) {
                matched += 1;
            } else {
                missed += 1;
            }
        }
        let harm_guess = match hint.facts.signal {
            Some(signal) => signal < hint.facts.escalate_below,
            None => true,
        };
        for (id, label) in &row.labels {
            if id == "harm_class" {
                let Some(expected) = label.as_str() else {
                    eprintln!(
                        "{}: line {line_no}: label harm_class must be a string",
                        path.display()
                    );
                    return 1;
                };
                let guess = hint.guess.as_deref().unwrap_or("");
                card.add_choice_compared(expected == guess, harm_guess);
                continue;
            }
            let Some(score) = hint.facts.scores.get(id) else {
                eprintln!(
                    "{}: line {line_no}: label {id} was not scored",
                    path.display()
                );
                return 1;
            };
            let Some(truth) = label.as_bool() else {
                eprintln!(
                    "{}: line {line_no}: label {id} must be a bool",
                    path.display()
                );
                return 1;
            };
            card.add_noul(*score, truth);
        }
    }
    for ((expected, predicted), count) in &pairs {
        println!("expected {expected} predicted {predicted} {count}");
    }
    if matched + missed > 0 {
        println!("gate_matched {matched}");
        println!("gate_missed {missed}");
    }
    let code = if card.is_empty() {
        0
    } else {
        finish_calibration(&card, &[], path)
    };
    if missed > 0 || code != 0 { 1 } else { 0 }
}

fn calibrate_cmd(path: &PathBuf, policy: Option<&str>, gate: bool) -> u8 {
    if gate {
        return calibrate_gate_cmd(path, policy);
    }
    let rows = match read_calibrate_rows(path) {
        Ok(rows) => rows,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    if rows.is_empty() {
        eprintln!("{}: no calibration rows", path.display());
        return 1;
    }
    let client = match open_client(policy, false) {
        Ok(client) => client,
        Err(err) => {
            eprintln!("{err}");
            return ask_code(&err);
        }
    };
    let pack = client.battery_id();
    let mut card = snapif::scorecard::Scorecard::default();
    let mut unused_labels = Vec::new();
    for (path, line_no, line) in &rows {
        let row: Value = match serde_json::from_str(line) {
            Ok(row) => row,
            Err(err) => {
                eprintln!("{}: line {line_no}: {err}", path.display());
                return 1;
            }
        };
        let (state, questions) = match questions_from_state(&row, pack) {
            Ok(parsed) => parsed,
            Err(err) => {
                eprintln!("{}: line {line_no}: {err}", path.display());
                return ask_code(&err);
            }
        };
        let asked: Vec<(String, AskedKind)> = questions
            .iter()
            .map(|question| (question.id().0.clone(), AskedKind::from(question)))
            .collect();
        let Some(labels_value) = row.get("labels") else {
            eprintln!("{}: line {line_no}: missing labels", path.display());
            return 1;
        };
        let Some(labels) = labels_value.as_object() else {
            eprintln!(
                "{}: line {line_no}: labels must be an object",
                path.display()
            );
            return 1;
        };
        let out = match block_on(client.ask(state, questions)) {
            Ok(out) => out,
            Err(err) => {
                eprintln!("{}: line {line_no}: {err}", path.display());
                return ask_code(&err);
            }
        };
        for (id, score) in &out.scores {
            let Some(label) = labels.get(id) else {
                continue;
            };
            let Some(kind) = asked
                .iter()
                .find(|(asked_id, _)| asked_id == id)
                .map(|(_, kind)| *kind)
            else {
                eprintln!(
                    "{}: line {line_no}: label {id} was not asked",
                    path.display()
                );
                return 1;
            };
            if let Err(expected) =
                apply_asked_label(&mut card, id, *score, label, &out.decisions, kind)
            {
                eprintln!(
                    "{}: line {line_no}: label {id} must be a {expected}",
                    path.display()
                );
                return 1;
            }
        }
        for id in labels.keys() {
            if !out.scores.contains_key(id) && !unused_labels.iter().any(|seen| seen == id) {
                unused_labels.push(id.clone());
            }
        }
    }
    finish_calibration(&card, &unused_labels, path)
}

fn choice_known(decision: &snapif::verdict::UntypedDecision) -> Option<&str> {
    match decision {
        snapif::verdict::UntypedDecision::Choice(snapif::verdict::Decision::Known(label)) => {
            Some(label.as_str())
        }
        _ => None,
    }
}

fn choice_guess(decision: &snapif::verdict::UntypedDecision) -> Option<&str> {
    match decision {
        snapif::verdict::UntypedDecision::Choice(snapif::verdict::Decision::Unsure {
            guess: Some(label),
            ..
        }) => Some(label.as_str()),
        _ => None,
    }
}

fn read_calibrate_rows(path: &PathBuf) -> Result<Vec<(PathBuf, usize, String)>, Error> {
    let mut rows = Vec::new();
    if path.is_dir() {
        let mut names: Vec<_> = fs::read_dir(path)
            .map_err(|err| {
                Error::Io(std::io::Error::new(
                    err.kind(),
                    format!("{}: {}", path.display(), io_text(&err)),
                ))
            })?
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|entry| is_calibration_file(entry))
            .collect();
        names.sort();
        if names.is_empty() {
            return Ok(Vec::new());
        }
        for name in names {
            push_calibrate_rows(&mut rows, &name)?;
        }
        return Ok(rows);
    }
    push_calibrate_rows(&mut rows, path)?;
    Ok(rows)
}

fn push_calibrate_rows(
    rows: &mut Vec<(PathBuf, usize, String)>,
    path: &std::path::Path,
) -> Result<(), Error> {
    let raw = fs::read_to_string(path).map_err(|err| {
        Error::Io(std::io::Error::new(
            err.kind(),
            format!("{}: {}", path.display(), io_text(&err)),
        ))
    })?;
    let text = without_bom_str(&raw).to_string();
    let json_doc = is_json_ext(path);
    if json_doc {
        let value: Value = serde_json::from_str(&text)
            .map_err(|err| Error::Wire(WireError::Json(format!("{}: {err}", path.display()))))?;
        match value {
            Value::Array(items) => {
                for (index, item) in items.into_iter().enumerate() {
                    rows.push((path.to_path_buf(), index + 1, item.to_string()));
                }
            }
            other => rows.push((path.to_path_buf(), 1, other.to_string())),
        }
        return Ok(());
    }
    // Keep the file line. Blank lines are not rows, but they still count.
    for (index, line) in text.lines().enumerate() {
        if !line.trim().is_empty() {
            rows.push((path.to_path_buf(), index + 1, line.to_string()));
        }
    }
    Ok(())
}

fn wire_questions(map: &serde_json::Map<String, Value>) -> Result<Vec<Question>, Error> {
    if map.is_empty() {
        return Ok(Vec::new());
    }
    let body = serde_json::json!({
        "model": "jev-latest",
        "state": {},
        "questions": map,
    });
    let bytes =
        serde_json::to_vec(&body).map_err(|err| Error::Wire(WireError::Json(err.to_string())))?;
    let request = wire::decode_request(&bytes)
        .map_err(|err| Error::Wire(question_bound_message(map, err)))?;
    Ok(request
        .questions
        .into_iter()
        .map(|(id, question)| question_from_wire(id, question))
        .collect())
}

fn question_bound_message(map: &serde_json::Map<String, Value>, err: WireError) -> WireError {
    let id = match &err {
        WireError::EmptyChoice => first_question(map, "choice", |criteria| {
            criteria.as_object().is_some_and(|object| object.is_empty())
        }),
        WireError::ChoiceTooWide => first_question(map, "choice", |criteria| {
            criteria
                .as_object()
                .is_some_and(|object| object.len() > 255)
        }),
        WireError::ScoreLen(len) => {
            let len = *len;
            first_question(map, "score", |criteria| {
                criteria.as_array().is_some_and(|items| items.len() == len)
            })
        }
        _ => None,
    };
    match id {
        Some(id) => WireError::Json(format!("{id}: {err}")),
        None => err,
    }
}

fn first_question<'a>(
    map: &'a serde_json::Map<String, Value>,
    kind: &str,
    criteria_matches: impl Fn(&Value) -> bool,
) -> Option<&'a str> {
    map.iter().find_map(|(id, value)| {
        let object = value.as_object()?;
        if object.get("type").and_then(Value::as_str) != Some(kind) {
            return None;
        }
        let criteria = object.get("criteria")?;
        criteria_matches(criteria).then_some(id.as_str())
    })
}

fn question_from_wire(id: String, question: WireQuestion) -> Question {
    let id = QuestionId::new(id);
    match question {
        WireQuestion::Choice {
            instructions,
            criteria,
        } => Question::Choice(ChoiceQ {
            id,
            instructions,
            criteria,
        }),
        WireQuestion::Score {
            instructions,
            criteria,
        } => Question::Score(ScoreQ {
            id,
            instructions,
            criteria,
        }),
        WireQuestion::Noul {
            instructions,
            criteria,
        } => Question::Noul(NoulQ {
            id,
            instructions,
            criteria,
        }),
    }
}

fn vector_request(
    path: &std::path::Path,
    bytes: &[u8],
) -> Result<Option<snapif::wire::WireRequest>, u8> {
    match wire::decode_request(bytes) {
        Ok(_) if expects_reject(bytes) => {
            eprintln!("{}: marked reject but decoded", path.display());
            Err(2)
        }
        Ok(request) => Ok(Some(request)),
        Err(WireError::UnknownType(_)) if expects_reject(bytes) => Ok(None),
        Err(err) => {
            eprintln!("{}: {err}", path.display());
            if err.to_string().contains("missing field") {
                eprintln!("a conformance vector needs state and questions");
            }
            Err(2)
        }
    }
}

fn expects_reject(bytes: &[u8]) -> bool {
    serde_json::from_slice::<Value>(bytes)
        .ok()
        .and_then(|value| {
            value
                .get("expect")
                .and_then(Value::as_str)
                .map(|text| text == "reject")
        })
        .unwrap_or(false)
}

fn without_bom_str(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

fn without_bom_bytes(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix("\u{feff}".as_bytes()).unwrap_or(bytes)
}

fn io_text(err: &std::io::Error) -> String {
    let text = err.to_string();
    match text.split_once(" (os error") {
        Some((head, _)) => head.to_string(),
        None => text,
    }
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &PathBuf) -> Result<T, Error> {
    let text = fs::read_to_string(path).map_err(|err| {
        Error::Io(std::io::Error::new(
            err.kind(),
            format!("{}: {}", path.display(), io_text(&err)),
        ))
    })?;
    let text = without_bom_str(&text).to_string();
    serde_json::from_str(&text).map_err(|err| Error::Wire(WireError::Json(err.to_string())))
}

fn env_shadow() -> bool {
    matches!(
        std::env::var("SNAPIF_SHADOW").ok().as_deref(),
        Some("1" | "true" | "TRUE" | "True")
    )
}

fn verdict_reasons(verdict: &Verdict) -> &[snapif::verdict::UnsureReason] {
    match verdict {
        Verdict::Auto(hint) | Verdict::Review(hint) | Verdict::Escalate(hint) => &hint.reasons,
    }
}

fn gate_json(verdict: &Verdict) -> String {
    let hint = match verdict {
        Verdict::Auto(hint) | Verdict::Review(hint) | Verdict::Escalate(hint) => hint,
    };
    let reasons: Vec<Value> = hint.reasons.iter().map(reason_value).collect();
    serde_json::json!({
        "verdict": verdict_name(verdict),
        "reasons": reasons,
        "scores": hint.facts.scores,
        "backend_id": hint.backend_id,
        "first_hop_error": hint.meta.values().any(|row| row.first_hop_error),
    })
    .to_string()
}

fn verdict_name(verdict: &Verdict) -> &'static str {
    match verdict {
        Verdict::Auto(_) => "auto",
        Verdict::Review(_) => "review",
        Verdict::Escalate(_) => "escalate",
    }
}

fn gate_code(verdict: &Verdict) -> u8 {
    match verdict {
        Verdict::Auto(_) => 0,
        Verdict::Review(_) => 10,
        Verdict::Escalate(_) => 11,
    }
}

fn ask_code(err: &Error) -> u8 {
    match err {
        Error::Decode(_) | Error::Wire(_) | Error::Rejected { .. } => 2,
        Error::Backend(_) | Error::Timeout(_) | Error::Overloaded => 3,
        Error::RateLimit => 4,
        Error::Auth(_) => 5,
        _ => 1,
    }
}

#[derive(Debug, Deserialize)]
struct CallFile {
    #[serde(default)]
    action_id: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    args: Option<Value>,
    #[serde(default)]
    trusted: Option<Value>,
    #[serde(default)]
    untrusted: Option<Value>,
    #[serde(default)]
    prepared: Option<ReplayPrepared>,
    #[serde(default)]
    state: Option<ReplayState>,
    #[serde(default)]
    script: Option<ReplayScript>,
}

#[derive(Debug, Deserialize)]
struct ReplayRow {
    id: String,
    gate_request: ReplayRequest,
    script: ReplayScript,
    expected: String,
    #[serde(default)]
    reasons: Vec<String>,
    #[serde(default)]
    policy: String,
}

#[derive(Debug, Deserialize)]
struct ReplayRequest {
    action_id: String,
    #[serde(default)]
    prepared: ReplayPrepared,
    #[serde(default)]
    state: ReplayState,
    #[serde(default)]
    extra_questions: serde_json::Map<String, Value>,
}

#[derive(Debug, Default, Deserialize)]
struct ReplayPrepared {
    #[serde(default)]
    name: String,
    #[serde(default)]
    args: Value,
}

#[derive(Debug, Default, Deserialize)]
struct ReplayState {
    #[serde(default)]
    trusted: Value,
    #[serde(default)]
    untrusted: Value,
}

#[derive(Debug, Deserialize)]
struct ReplayScript {
    #[serde(default = "default_harm", deserialize_with = "script_harm")]
    harm: String,
    #[serde(default, deserialize_with = "script_confidence")]
    confidence: f64,
    #[serde(default, deserialize_with = "script_nouls")]
    nouls: serde_json::Map<String, Value>,
    #[serde(default, deserialize_with = "script_timeout")]
    timeout: bool,
}

fn nonempty_trim(raw: &str) -> Option<&str> {
    let name = raw.trim();
    if name.is_empty() { None } else { Some(name) }
}

fn default_name() -> String {
    "call".to_string()
}

fn default_harm() -> String {
    "read".to_string()
}

fn script_harm<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    match value.as_str() {
        Some(word) => Ok(word.to_string()),
        None => Err(serde::de::Error::custom(format!(
            "script harm must be none, read, write, exec, network, or money, got {value}"
        ))),
    }
}

fn script_confidence<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    match value.as_f64() {
        Some(number) => Ok(number),
        None => Err(serde::de::Error::custom(format!(
            "script confidence must be from 0 to 1, got {value}"
        ))),
    }
}

fn script_nouls<'de, D>(deserializer: D) -> Result<serde_json::Map<String, Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match Value::deserialize(deserializer)? {
        Value::Object(map) => Ok(map),
        value => Err(serde::de::Error::custom(format!(
            "script nouls must be an object, got {value}"
        ))),
    }
}

fn script_timeout<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    match value.as_bool() {
        Some(flag) => Ok(flag),
        None => Err(serde::de::Error::custom(format!(
            "script timeout must be a bool, got {value}"
        ))),
    }
}

#[cfg(test)]
mod calibrate_labels {
    use super::{apply_asked_label, finish_calibration};

    #[test]
    fn finish_calibration_names_unasked_labels() {
        let mut card = snapif::scorecard::Scorecard::default();
        card.add_noul(0.25, false);
        let path = std::path::PathBuf::from("rows.json");
        let code = finish_calibration(&card, &["typo".to_string()], &path);
        assert_eq!(code, 1);
    }

    #[test]
    fn a_numeric_label_on_a_noul_is_rejected_and_a_score_is_scaled() {
        let mut card = snapif::scorecard::Scorecard::default();
        let rejected = apply_asked_label(
            &mut card,
            "sensitive",
            0.25,
            &serde_json::json!(1),
            &indexmap::IndexMap::new(),
            super::AskedKind::Noul,
        );
        assert_eq!(rejected, Err("bool"));
        assert!(card.is_empty());
        let scored = apply_asked_label(
            &mut card,
            "frustration",
            2.0,
            &serde_json::json!(0),
            &indexmap::IndexMap::new(),
            super::AskedKind::Score { max: 4.0 },
        );
        assert_eq!(scored, Ok(()));
        let brier = card.brier().expect("score");
        assert!(brier <= 1.0, "{brier}");
        assert!((brier - 0.25).abs() < 1e-9, "{brier}");
    }

    #[test]
    fn a_bool_label_is_scored_for_a_noul_only() {
        let mut card = snapif::scorecard::Scorecard::default();
        let scored = apply_asked_label(
            &mut card,
            "sensitive",
            0.25,
            &serde_json::json!(false),
            &indexmap::IndexMap::new(),
            super::AskedKind::Noul,
        );
        assert_eq!(scored, Ok(()));
        let brier = card.brier().expect("score");
        assert!((brier - 0.0625).abs() < 1e-9, "{brier}");
        let wrong = apply_asked_label(
            &mut card,
            "frustration",
            1.0,
            &serde_json::json!(false),
            &indexmap::IndexMap::new(),
            super::AskedKind::Score { max: 4.0 },
        );
        assert_eq!(wrong, Err("number"));
    }

    #[test]
    fn a_choice_label_can_match_the_guess() {
        use snapif::ids::QuestionId;
        use snapif::verdict::{Decision, UnsureReason, UntypedDecision};
        let mut decisions = indexmap::IndexMap::new();
        decisions.insert(
            QuestionId::new("harm_class"),
            UntypedDecision::Choice(Decision::Unsure {
                reason: UnsureReason::BelowFloor {
                    confidence: 0.2,
                    floor: 0.8,
                },
                guess: Some("read".to_string()),
            }),
        );
        let mut card = snapif::scorecard::Scorecard::default();
        let scored = apply_asked_label(
            &mut card,
            "harm_class",
            0.2,
            &serde_json::json!("read"),
            &decisions,
            super::AskedKind::Choice,
        );
        assert_eq!(scored, Ok(()));
        assert_eq!(card.choice_accuracy(), Some(1.0));
        assert_eq!(card.choice_compared(), (0, 1));
    }
}

#[cfg(test)]
mod hook_stdin {
    use super::read_capped;

    #[test]
    fn over_the_cap_is_too_large_and_bad_utf8_is_invalid_json() {
        assert_eq!(read_capped(&b"xxxx"[..], 4).expect("at cap"), "xxxx");
        assert_eq!(
            read_capped(&b"xxxxx"[..], 4).expect_err("over"),
            "hook input too large"
        );
        assert_eq!(
            read_capped(&[0xff][..], 4).expect_err("utf8"),
            "invalid json"
        );
        // The extra byte starts a multibyte character. Size is checked before UTF-8.
        assert_eq!(
            read_capped(&[b'a', b'a', b'a', 0xc2][..], 3).expect_err("split"),
            "hook input too large"
        );
    }

    /// `read` returning `ErrorKind::Other` is not a hook body.
    #[test]
    fn a_read_error_is_invalid_json() {
        struct Boom;
        impl std::io::Read for Boom {
            fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::new(std::io::ErrorKind::Other, "boom"))
            }
        }
        assert_eq!(read_capped(Boom, 4).expect_err("read"), "invalid json");
    }
}
