// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See src/main.rs.

//! Plays whole games by itself, and reports what went right: `cargo test --test playtest`.
//!
//! Each `tests/playtest/*.txt` has the keys and clicks of a game (see `src/playtest/mod.rs`), and the
//! `.expected` file next to it has what must come out: the drawing, the characters, the dice and the
//! sound of every frame, and the files that the game wrote.  The first ones were recorded from games
//! that were equal to those of the original C version.
//!
//! - `cargo test --test playtest -- menus` only runs the tests with "menus" in their name
//! - `cargo test --test playtest -- --include-ignored` also opens the real game for a moment
//! - `cargo test --test playtest -- --record` accepts what the game does now as the right thing
//!
//! The report is also written to `target/playtest/relatorio.md`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const GAME: &str = env!("CARGO_BIN_EXE_soulfu");
const TIME_LIMIT: Duration = Duration::from_secs(300);
/// What a frame's summary is about, in the order of [`Frame`].
const PARTS: [&str; 4] = ["desenho", "personagens", "sorteios", "som"];

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| arguments.iter().any(|argument| argument == flag);
    let options = Options {
        record: has("--record"),
        with_window: has("--include-ignored") || has("--ignored"),
        filters: arguments.iter().filter(|argument| !argument.starts_with('-')).cloned().collect(),
    };
    let tests: Vec<Test> = find_tests().into_iter().filter(|test| options.wants(&test.name)).collect();
    if has("--list") {
        tests.iter().for_each(|test| println!("{}: test", test.name));
        return ExitCode::SUCCESS;
    }
    if tests.is_empty() {
        return ExitCode::SUCCESS;
    }
    if !cfg!(debug_assertions) {
        println!("\nAs partidas de teste não rodaram: elas precisam de `cargo test` sem `--release`.\n");
        return ExitCode::SUCCESS;
    }
    println!("\nRodando {} testes do jogo...", tests.len());
    let start = Instant::now();
    let results = run_all(&tests, &options);
    let report = Report { tests: &tests, results: &results, time: start.elapsed(), record: options.record };
    print!("{}", report.table());
    let path = folder().join("relatorio.md");
    match std::fs::write(&path, report.markdown()) {
        Ok(()) => println!("\nRelatório: {}\n", path.display()),
        Err(e) => println!("\nO relatório não pôde ser gravado em {}: {e}\n", path.display()),
    }
    if results.iter().any(|result| matches!(result.outcome, Outcome::Failed(_))) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

struct Options {
    record: bool,
    with_window: bool,
    filters: Vec<String>,
}

impl Options {
    fn wants(&self, name: &str) -> bool {
        self.filters.is_empty() || self.filters.iter().any(|filter| name.contains(filter.as_str()))
    }
}

/// Where everything that the tests make goes.
fn folder() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).with_file_name("playtest")
}

fn repository(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

// ---- the tests

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Makes the archive that all the others use
    Archive,
    /// Plays a game without a window
    Game,
    /// Opens the real game, and closes it
    Window,
}

struct Test {
    name: String,
    title: String,
    kind: Kind,
    /// The settings to start with
    config: String,
    /// TRUE if it's about the development tools
    devtool: bool,
}

/// The archive, all games in the folder, and the real window.
fn find_tests() -> Vec<Test> {
    let test = |name: &str, title: &str, kind| Test {
        name: name.into(),
        title: title.into(),
        kind,
        config: "one_player".into(),
        devtool: cfg!(feature = "devtool"),
    };
    let mut games = vec![];
    for entry in std::fs::read_dir(repository("tests/playtest")).expect("tests/playtest is missing") {
        let path = entry.expect("can't read tests/playtest").path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        // The second half of a game belongs to the first
        let Some(name) = name.strip_suffix(".txt").filter(|name| !name.ends_with(".then")) else { continue };
        let text = std::fs::read_to_string(&path).expect("can't read a test");
        let setting = |key: &str| text.lines().find_map(|line| line.strip_prefix("# ")?.strip_prefix(key));
        let mut game = test(name, setting("title: ").unwrap_or(name), Kind::Game);
        if let Some(config) = setting("config: ") {
            game.config = config.into();
        }
        game.devtool = setting("devtool").is_some();
        games.push(game);
    }
    games.sort_by(|a, b| a.name.cmp(&b.name));
    let mut tests = vec![test("archive", "Montar o datafile.sdf", Kind::Archive)];
    tests.append(&mut games);
    tests.push(test("window", "Abrir e fechar o jogo real", Kind::Window));
    tests
}

enum Outcome {
    Passed,
    Recorded,
    Failed(String),
    Skipped(&'static str),
}

struct TestResult {
    outcome: Outcome,
    frames: usize,
    time: Duration,
}

/// Runs the tests, a few at the same time.  The archive goes first.
fn run_all(tests: &[Test], options: &Options) -> Vec<TestResult> {
    let mut results: Vec<Option<TestResult>> = tests.iter().map(|_| None).collect();
    let mut waiting = vec![];
    for (i, test) in tests.iter().enumerate() {
        let reason = if test.devtool != cfg!(feature = "devtool") {
            if test.devtool {
                "precisa de --features devtool"
            } else {
                "roda sem --features devtool"
            }
        } else if test.kind == Kind::Window && !options.with_window {
            "abre uma janela, use --include-ignored"
        } else {
            waiting.push(i);
            continue;
        };
        results[i] = Some(TestResult { outcome: Outcome::Skipped(reason), frames: 0, time: Duration::ZERO });
    }

    let start = Instant::now();
    let archive = make_archive(options.record);
    let failed = matches!(archive, Outcome::Failed(_));
    if let Some(i) = tests.iter().position(|test| test.kind == Kind::Archive) {
        results[i] = Some(TestResult { outcome: archive, frames: 0, time: start.elapsed() });
    } else if let Outcome::Failed(why) = archive {
        println!("O datafile.sdf não ficou como devia: {why}");
    }
    if failed && !folder().join("datafile.sdf").exists() {
        for i in waiting {
            let why = Outcome::Skipped("não há datafile.sdf");
            results[i].get_or_insert(TestResult { outcome: why, frames: 0, time: Duration::ZERO });
        }
        return results.into_iter().flatten().collect();
    }

    // The window has the computer for itself
    let (mut alone, mut together): (Vec<_>, Vec<_>) =
        waiting.into_iter().filter(|i| tests[*i].kind != Kind::Archive).partition(|i| tests[*i].kind == Kind::Window);
    together.reverse();
    let results = Mutex::new(results);
    let work = |queue: &Mutex<Vec<usize>>| loop {
        let Some(i) = queue.lock().unwrap().pop() else { break };
        let start = Instant::now();
        let (outcome, frames) = match tests[i].kind {
            Kind::Window => (open_and_close(), 0),
            _ => play(&tests[i], options.record),
        };
        let result = TestResult { outcome, frames, time: start.elapsed() };
        println!("  {}: {}", tests[i].title, describe(&result.outcome));
        results.lock().unwrap()[i] = Some(result);
    };
    let threads = std::thread::available_parallelism().map_or(1, |cores| (cores.get() / 2).clamp(1, 6));
    let queue = Mutex::new(std::mem::take(&mut together));
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| work(&queue));
        }
    });
    work(&Mutex::new(std::mem::take(&mut alone)));
    results.into_inner().unwrap().into_iter().flatten().collect()
}

fn outcome(result: Result<bool, String>) -> Outcome {
    match result {
        Ok(true) => Outcome::Recorded,
        Ok(false) => Outcome::Passed,
        Err(why) => Outcome::Failed(why),
    }
}

/// Makes an empty folder for a test.
fn empty_folder(path: &Path) -> Result<(), String> {
    if path.exists() {
        std::fs::remove_dir_all(path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    std::fs::create_dir_all(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Starts the game in a folder, which is also where it keeps its settings.
fn start_game(folder: &Path, arguments: &[&str]) -> Result<Child, String> {
    let output = std::fs::File::create(folder.join("output.txt")).map_err(|e| e.to_string())?;
    let errors = output.try_clone().map_err(|e| e.to_string())?;
    let mut command = Command::new(GAME);
    command.args(arguments).current_dir(folder).env("HOME", folder);
    command.stdin(Stdio::null()).stdout(output).stderr(errors);
    command.spawn().map_err(|e| format!("o jogo não abriu: {e}"))
}

/// Waits until the game ends, but not forever.
fn wait_for(game: &mut Child, limit: Duration) -> Result<ExitStatus, String> {
    let start = Instant::now();
    loop {
        if let Some(status) = game.try_wait().map_err(|e| e.to_string())? {
            return Ok(status);
        }
        if start.elapsed() > limit {
            let _ = game.kill();
            let _ = game.wait();
            return Err(format!("o jogo não terminou em {} segundos", limit.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Errors in the game's own log.
fn logged_errors(folder: &Path) -> Vec<String> {
    let log = std::fs::read(folder.join("LOGFILE.TXT")).unwrap_or_default();
    let log = String::from_utf8_lossy(&log);
    let mut errors: Vec<String> = vec![];
    let mut in_error = false;
    for line in log.lines() {
        if line.starts_with("ERROR") {
            errors.push(line.into());
        } else if in_error && !line.starts_with("INFO") {
            // The rest of the same one
            *errors.last_mut().unwrap() += &format!(" {line}");
            continue;
        }
        in_error = line.starts_with("ERROR");
    }
    errors
}

fn check_exit(folder: &Path, status: ExitStatus) -> Result<(), String> {
    if status.success() {
        return Ok(());
    }
    let why = logged_errors(folder).pop().unwrap_or_else(|| format!("{status}"));
    Err(format!("o jogo parou com erro: {why}"))
}

/// Makes the archive, with some keys that take players to monsters and faraway rooms.
fn make_archive(record: bool) -> Outcome {
    let make = || {
        let (folder, data) = (folder(), folder().join("datadir"));
        empty_folder(&folder)?;
        empty_folder(&data)?;
        let error = |e: std::io::Error| format!("os dados não puderam ser copiados: {e}");
        for entry in std::fs::read_dir(repository("datadir")).map_err(error)? {
            let entry = entry.map_err(error)?;
            std::fs::copy(entry.path(), data.join(entry.file_name())).map_err(error)?;
        }
        let keys = std::fs::read_to_string(repository("tests/playtest/keys.src")).map_err(error)?;
        let chat = "  // Check for chat start...";
        change_script(&data.join("WMESSAGE.SRC"), chat, &format!("{keys}\n{chat}"))?;
        change_script(&data.join("WMAIN.SRC"), "#define CHEAT (SystemGet(SYS_KEYDOWN, 6, 0))", "#define CHEAT TRUE")?;

        let language = repository("language");
        let mut game = start_game(&folder, &["--pack", "datadir", &language.to_string_lossy()])?;
        let status = wait_for(&mut game, TIME_LIMIT)?;
        check_exit(&folder, status)?;
        if let Some(error) = logged_errors(&folder).first() {
            return Err(error.clone());
        }
        let archive = std::fs::read(folder.join("datafile.sdf")).map_err(error)?;
        let found = format!("{} bytes {:016x}\n", archive.len(), hash(HASH, &archive));
        compare_or_record("archive", &found, record, |expected| {
            (expected.trim() != found.trim())
                .then(|| "o conteúdo mudou (os scripts, os outros dados ou o compilador)".into())
        })
    };
    outcome(make())
}

fn change_script(path: &Path, from: &str, to: &str) -> Result<(), String> {
    // The scripts aren't in UTF-8
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text: String = bytes.iter().map(|byte| *byte as char).collect();
    if text.matches(from).count() != 1 {
        return Err(format!("{} mudou, e os testes não acharam mais esta linha: {from}", path.display()));
    }
    let bytes: Vec<u8> = text.replace(from, to).chars().map(|c| c as u8).collect();
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Compares something with its .expected file, or replaces the file.  Returns TRUE if it was replaced.
fn compare_or_record(
    name: &str,
    found: &str,
    record: bool,
    difference: impl Fn(&str) -> Option<String>,
) -> Result<bool, String> {
    let path = repository(&format!("tests/playtest/{name}.expected"));
    let expected = std::fs::read_to_string(&path).ok();
    let why = match &expected {
        Some(expected) => difference(expected),
        None => Some("ainda não há um resultado esperado, use --record".into()),
    };
    match why {
        None => Ok(false),
        Some(_) if record => {
            std::fs::write(&path, found).map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(true)
        }
        Some(why) => Err(why),
    }
}

/// Plays a game without a window, and compares it with the expected one.
fn play(test: &Test, record: bool) -> (Outcome, usize) {
    let mut frames = 0;
    let folder = folder().join(&test.name);
    let mut run = || {
        let error = |e: std::io::Error| e.to_string();
        empty_folder(&folder.join(".soulfu"))?;
        let config = repository(&format!("tests/playtest/{}.cfg", test.config));
        std::fs::copy(config, folder.join(".soulfu/CONFIG.DAT")).map_err(error)?;
        std::fs::copy(self::folder().join("datafile.sdf"), folder.join("datafile.sdf")).map_err(error)?;
        let mut found = Recording::default();
        for part in ["", ".then"] {
            let inputs = repository(&format!("tests/playtest/{}{part}.txt", test.name));
            if !inputs.exists() {
                continue;
            }
            let output = format!("frames{part}.txt");
            let mut game = start_game(&folder, &["--playtest", &inputs.to_string_lossy(), &output])?;
            let status = wait_for(&mut game, TIME_LIMIT);
            let text = std::fs::read_to_string(folder.join(&output)).map_err(error)?;
            if part == ".then" {
                found.second_part = found.frames.len();
            }
            found.add_frames(&text);
            frames = found.frames.len();
            status
                .and_then(|status| check_exit(&folder, status))
                .map_err(|why| format!("parou no quadro {frames}: {why}"))?;
            found.errors += logged_errors(&folder).len();
        }
        let _ = std::fs::remove_file(folder.join("datafile.sdf"));
        found.add_files(&folder)?;
        compare_or_record(&test.name, &found.to_text(), record, |expected| found.difference(expected))
    };
    let result = outcome(run());
    (result, frames)
}

/// Opens the real game in a window, and closes it like the X button does.
fn open_and_close() -> Outcome {
    let run = || {
        let folder = folder().join("window");
        let error = |e: std::io::Error| e.to_string();
        empty_folder(&folder.join(".soulfu"))?;
        std::fs::copy(repository("tests/playtest/one_player.cfg"), folder.join(".soulfu/CONFIG.DAT")).map_err(error)?;
        std::fs::copy(self::folder().join("datafile.sdf"), folder.join("datafile.sdf")).map_err(error)?;
        let mut game = start_game(&folder, &[])?;
        let start = Instant::now();
        let started = || std::fs::read_to_string(folder.join("LOGFILE.TXT")).is_ok_and(|log| log.contains("main loop"));
        while !started() {
            if let Some(status) = game.try_wait().map_err(error)? {
                check_exit(&folder, status)?;
                return Err("o jogo fechou antes de abrir o menu".into());
            }
            if start.elapsed() > Duration::from_secs(60) {
                let _ = game.kill();
                return Err("o menu não abriu em 60 segundos".into());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        std::thread::sleep(Duration::from_secs(2));
        if let Some(status) = game.try_wait().map_err(error)? {
            check_exit(&folder, status)?;
            return Err("o jogo fechou sozinho".into());
        }
        // Without /F it only asks the window to close
        let pid = game.id().to_string();
        let _ = Command::new("taskkill").args(["/PID", &pid]).stdout(Stdio::null()).stderr(Stdio::null()).status();
        let status = wait_for(&mut game, Duration::from_secs(15))?;
        check_exit(&folder, status)?;
        match logged_errors(&folder).first() {
            Some(error) => Err(error.clone()),
            None => Ok(false),
        }
    };
    outcome(run())
}

// ---- what comes out of a game

/// The start of a [`hash`].
const HASH: u64 = 0xcbf29ce484222325;

/// Adds some bytes to a 64 bit FNV-1a hash.
fn hash(from: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(from, |hash, byte| (hash ^ *byte as u64).wrapping_mul(0x100000001b3))
}

/// One byte for each of the [`PARTS`].  They depend on all frames before this one too, so they stay
/// different after the first difference.
type Frame = [u8; 4];

#[derive(Default)]
struct Recording {
    frames: Vec<Frame>,
    hashes: [u64; 4],
    /// The frame where the game was opened again, if it was
    second_part: usize,
    /// Errors in the log
    errors: usize,
    /// Name, size and hash
    files: Vec<String>,
}

impl Recording {
    /// Reads the summaries that the game made, see `playtest_frame`.
    fn add_frames(&mut self, text: &str) {
        for line in text.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            // frame calls C gl G state S random R sound S
            let &[_, _, calls, _, drawing, _, state, _, random, _, sound] = &words[..] else { continue };
            self.hashes[0] = hash(self.hashes[0], calls.as_bytes());
            for (all, new) in self.hashes.iter_mut().zip([drawing, state, random, sound]) {
                *all = hash(*all, new.as_bytes());
            }
            self.frames.push(self.hashes.map(|hash| (hash >> 40) as u8));
        }
    }

    /// Adds the settings and saved games.
    fn add_files(&mut self, folder: &Path) -> Result<(), String> {
        let error = |e: std::io::Error| e.to_string();
        for place in ["", ".soulfu/"] {
            for entry in std::fs::read_dir(folder.join(place)).map_err(error)? {
                let entry = entry.map_err(error)?;
                let name = entry.file_name().to_string_lossy().into_owned();
                let ours = ["LOGFILE.TXT", "output.txt", "frames.txt", "frames.then.txt"].contains(&name.as_str());
                if ours || entry.path().is_dir() {
                    continue;
                }
                let contents = std::fs::read(entry.path()).map_err(error)?;
                self.files.push(format!("{place}{name} {} {:016x}", contents.len(), hash(HASH, &contents)));
            }
        }
        self.files.sort();
        Ok(())
    }

    /// The contents of an .expected file.
    fn to_text(&self) -> String {
        let mut text = String::from("# Made with: cargo test --test playtest -- --record\n");
        for file in &self.files {
            let _ = writeln!(text, "file {file}");
        }
        let _ = writeln!(text, "errors {}", self.errors);
        for frames in self.frames.chunks(16) {
            let frames: Vec<String> =
                frames.iter().map(|[a, b, c, d]| format!("{a:02x}{b:02x}{c:02x}{d:02x}")).collect();
            let _ = writeln!(text, "{}", frames.join(" "));
        }
        text
    }

    fn from_text(text: &str) -> Recording {
        let mut recording = Recording::default();
        for line in text.lines().filter(|line| !line.starts_with('#')) {
            if let Some(file) = line.strip_prefix("file ") {
                recording.files.push(file.into());
            } else if let Some(errors) = line.strip_prefix("errors ") {
                recording.errors = errors.parse().unwrap_or(0);
            } else {
                let frames = line.split_whitespace().filter_map(|frame| u32::from_str_radix(frame, 16).ok());
                recording.frames.extend(frames.map(u32::to_be_bytes));
            }
        }
        recording
    }

    /// Says how this isn't what was expected.
    fn difference(&self, expected: &str) -> Option<String> {
        let expected = Recording::from_text(expected);
        let mut pairs = self.frames.iter().zip(&expected.frames);
        if let Some(frame) = pairs.position(|(found, expected)| found != expected) {
            let (found, expected) = (self.frames[frame], expected.frames[frame]);
            let parts: Vec<&str> = (0..4).filter(|i| found[*i] != expected[*i]).map(|i| PARTS[i]).collect();
            let (frame, part) = match frame.checked_sub(self.second_part) {
                Some(frame) if self.second_part > 0 => (frame, " da segunda parte"),
                _ => (frame, ""),
            };
            return Some(format!("diferença a partir do quadro {frame}{part}: {}", parts.join(", ")));
        }
        if self.frames.len() != expected.frames.len() {
            return Some(format!("terminou no quadro {}, e não no {}", self.frames.len(), expected.frames.len()));
        }
        let name = |file: &String| file.split(' ').next().unwrap_or_default().to_owned();
        let changed = self.files.iter().filter(|file| !expected.files.contains(file)).map(name);
        let missing = expected.files.iter().map(name).filter(|file| !self.files.iter().any(|f| name(f) == *file));
        let files: Vec<String> = changed.chain(missing).collect();
        if !files.is_empty() {
            return Some(format!("arquivo diferente: {}", files.join(", ")));
        }
        (self.errors != expected.errors)
            .then(|| format!("{} erros no LOGFILE.TXT, e não {}", self.errors, expected.errors))
    }
}

// ---- the report

fn describe(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Passed => "passou".into(),
        Outcome::Recorded => "gravado de novo".into(),
        Outcome::Failed(why) => format!("FALHOU: {why}"),
        Outcome::Skipped(why) => format!("não rodou ({why})"),
    }
}

struct Report<'a> {
    tests: &'a [Test],
    results: &'a [TestResult],
    time: Duration,
    record: bool,
}

impl Report<'_> {
    fn count(&self, wanted: impl Fn(&Outcome) -> bool) -> usize {
        self.results.iter().filter(|result| wanted(&result.outcome)).count()
    }

    fn summary(&self) -> String {
        let passed = self.count(|outcome| matches!(outcome, Outcome::Passed));
        let recorded = self.count(|outcome| matches!(outcome, Outcome::Recorded));
        let failed = self.count(|outcome| matches!(outcome, Outcome::Failed(_)));
        let skipped = self.count(|outcome| matches!(outcome, Outcome::Skipped(_)));
        let mut text = format!("Passaram: {passed}. Falharam: {failed}. Não rodaram: {skipped}.");
        if self.record {
            let _ = write!(text, " Gravados de novo: {recorded}.");
        }
        let frames: usize = self.results.iter().map(|result| result.frames).sum();
        let _ = write!(text, " Foram {frames} quadros em {:.0} segundos.", self.time.as_secs_f32());
        text
    }

    /// For the console.
    fn table(&self) -> String {
        let width = self.tests.iter().map(|test| test.title.chars().count()).max().unwrap_or(0);
        let mut text = String::from("\n");
        for (test, result) in self.tests.iter().zip(self.results) {
            let _ = writeln!(text, "  {:width$}  {}", test.title, describe(&result.outcome));
        }
        let _ = writeln!(text, "\n{}", self.summary());
        text
    }

    fn markdown(&self) -> String {
        let mut text = format!("# Testes do SoulFu\n\n{}\n\n", self.summary());
        text += "| Teste | Resultado | Quadros | Tempo |\n|---|---|---|---|\n";
        for (test, result) in self.tests.iter().zip(self.results) {
            let ran = !matches!(result.outcome, Outcome::Skipped(_));
            let frames = if result.frames > 0 { result.frames.to_string() } else { String::new() };
            let time = if ran { format!("{:.1} s", result.time.as_secs_f32()) } else { String::new() };
            let _ = writeln!(text, "| {} | {} | {frames} | {time} |", test.title, describe(&result.outcome));
        }
        let mut failed = self.tests.iter().zip(self.results).filter(|(_, r)| matches!(r.outcome, Outcome::Failed(_)));
        if let Some((test, _)) = failed.next() {
            text += "\nCada teste deixa o que gravou, inclusive o LOGFILE.TXT, em `target/playtest`. ";
            let _ = writeln!(text, "Para repetir só um deles: `cargo test --test playtest -- {}`.", test.name);
            text += "\nSe a mudança foi de propósito, `cargo test --test playtest -- --record` grava o resultado ";
            text += "atual como o esperado.\n";
        }
        text += "\nEstes testes não cobrem um gamepad de verdade, o som de ouvido nem a imagem final na tela.\n";
        text
    }
}
