//! The window around the engine. The web view may call the commands below and
//! nothing else: it has no access to files, the shell or the network.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod desk;
mod view;

use desk::Desk;
use prowess_engine::Engine;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use view::{Details, Health, Offer, Overview, PlanView, Request, Rules, Source, Update};

type Answer<T> = Result<T, String>;

/// The folder is chosen in a system dialog, so the web view never names one.
/// Returns false if the user cancelled.
#[tauri::command(async)]
fn choose_project(app: AppHandle, desk: State<'_, Desk>) -> Answer<bool> {
    let chosen = app.dialog().file().blocking_pick_folder();
    let Some(folder) = chosen else {
        return Ok(false);
    };
    let folder = folder.into_path().map_err(|error| error.to_string())?;
    desk.open(Some(folder)).map(|()| true)
}

#[tauri::command(async)]
fn close_project(desk: State<'_, Desk>) -> Answer<()> {
    desk.open(None)
}

#[tauri::command(async)]
fn overview(desk: State<'_, Desk>) -> Answer<Overview> {
    desk.overview()
}

#[tauri::command(async)]
fn details(desk: State<'_, Desk>, name: String) -> Answer<Details> {
    desk.details(&name)
}

#[tauri::command(async)]
fn read_file(desk: State<'_, Desk>, name: String, path: String) -> Answer<String> {
    desk.read_file(&name, &path)
}

#[tauri::command(async)]
fn updates(desk: State<'_, Desk>) -> Answer<Vec<Update>> {
    desk.updates()
}

#[tauri::command(async)]
fn rules(desk: State<'_, Desk>) -> Answer<Rules> {
    desk.rules()
}

#[tauri::command(async)]
fn choose_agents(desk: State<'_, Desk>, ids: Vec<String>) -> Answer<()> {
    desk.choose_agents(&ids)
}

#[tauri::command(async)]
fn health(desk: State<'_, Desk>) -> Answer<Vec<Health>> {
    desk.health()
}

#[tauri::command(async)]
fn sources(desk: State<'_, Desk>) -> Answer<Vec<Source>> {
    desk.sources()
}

#[tauri::command(async)]
fn search(desk: State<'_, Desk>, text: String) -> Answer<Vec<Offer>> {
    desk.search(&text)
}

#[tauri::command(async)]
fn look_at(desk: State<'_, Desk>, source: String) -> Answer<Vec<Offer>> {
    desk.look_at(&source)
}

#[tauri::command(async)]
fn forget_source(desk: State<'_, Desk>, source: String) -> Answer<()> {
    desk.forget_source(&source)
}

#[tauri::command(async)]
fn plan(desk: State<'_, Desk>, request: Request) -> Answer<PlanView> {
    desk.plan(request)
}

#[tauri::command(async)]
fn apply(desk: State<'_, Desk>, id: u32, allow_critical: bool) -> Answer<()> {
    desk.apply(id, allow_critical)
}

#[tauri::command(async)]
fn discard(desk: State<'_, Desk>) {
    desk.discard();
}

fn main() {
    let cwd = std::env::current_dir().unwrap_or_default();
    let Some(engine) = Engine::from_environment(&cwd) else {
        eprintln!("could not find your home folder");
        std::process::exit(1);
    };
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Desk::new(engine))
        .invoke_handler(tauri::generate_handler![
            choose_project,
            close_project,
            overview,
            details,
            read_file,
            updates,
            rules,
            choose_agents,
            health,
            sources,
            search,
            look_at,
            forget_source,
            plan,
            apply,
            discard
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("could not open the window: {error}");
        std::process::exit(1);
    }
}
