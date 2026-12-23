// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The window around the engine. The web view may call the commands below and
//! nothing else: it has no access to files, the shell or the network.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod accepted;
mod cost;
mod desk;
mod discover;
mod hooks;
mod instructions;
mod kept;
mod labels;
mod link;
mod look;
mod opinion;
mod own;
use own::{MadePlugin, PluginRecipe};
mod plugins;
mod project;
mod related;
mod server_shelf;
mod servers;
mod sets;
mod setup;
#[cfg(test)]
mod tests;
mod topics;
mod trial;
mod update;
mod view;
mod writing;

use cost::CostView;
use desk::Desk;
use instructions::{GuidePlan, GuideText, Guides};
use plugins::{PluginPlanView, PluginQuery, PluginRequest, PluginShelf, PluginSigns, Plugins};
use prowess_agents::OwnAgent;
use prowess_engine::Engine;
use server_shelf::{ServerQuery, ServerShelf};
use servers::{
    SafeKeys, ServerDraft, ServerOffer, ServerPlanView, ServerRequest, Servers, UpkeepView,
};
use sets::{MemberView, SetPlanView, SetSwitch, Sets};
use setup::{SetupPlanView, SetupSaved};
use std::path::PathBuf;
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager, State, Theme, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;
use trial::{TrialPlanView, TrialView};
use view::{
    Adopted, Details, DiffLine, Health, Offer, Overview, PlanView, ProjectView, Query, Relation,
    Request, Rules, Scanned, Shelf, Source, Update,
};

type Answer<T> = Result<T, String>;

/// Gives the window the look the page has. Returns whether the system draws a
/// material behind the page, which may then be see-through.
#[tauri::command(async)]
fn dress_window(window: WebviewWindow, theme: &str) -> Answer<bool> {
    let theme = match theme {
        "light" => Some(Theme::Light),
        "dark" => Some(Theme::Dark),
        _ => None,
    };
    window.set_theme(theme).map_err(|error| error.to_string())?;
    Ok(has_material(&window))
}

/// Mica exists from Windows 11 on.
#[cfg(windows)]
fn has_material(window: &WebviewWindow) -> bool {
    window_vibrancy::apply_mica(window, None).is_ok()
}

#[cfg(not(windows))]
fn has_material(_: &WebviewWindow) -> bool {
    false
}

/// The licences of what is inside the app. Only the packages have the list.
#[tauri::command(async)]
fn licences(app: AppHandle) -> Answer<String> {
    let file = app
        .path()
        .resolve("THIRD-PARTY.txt", BaseDirectory::Resource)
        .map_err(|error| error.to_string())?;
    std::fs::read_to_string(file)
        .map_err(|_| "The list is made when Prowess is packed, and this one was not.".into())
}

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
fn scan(desk: State<'_, Desk>) -> Answer<Vec<Scanned>> {
    desk.scan()
}

#[tauri::command(async)]
fn inspect(desk: State<'_, Desk>, source: String, path: String) -> Answer<Details> {
    desk.inspect(&source, &path)
}

#[tauri::command(async)]
fn glance(desk: State<'_, Desk>, source: String, path: String) -> Answer<Option<String>> {
    desk.glance(&source, &path)
}

#[tauri::command(async)]
fn read_inspected(desk: State<'_, Desk>, path: String) -> Answer<String> {
    desk.read_inspected(&path)
}

#[tauri::command(async)]
fn news(desk: State<'_, Desk>, id: u32, name: String) -> Answer<Vec<String>> {
    desk.news(id, &name)
}

#[tauri::command(async)]
fn compare(desk: State<'_, Desk>, id: u32, name: String, path: String) -> Answer<Vec<DiffLine>> {
    desk.compare(id, &name, &path)
}

#[tauri::command(async)]
fn project(desk: State<'_, Desk>) -> Answer<Option<ProjectView>> {
    desk.project()
}

#[tauri::command(async)]
fn recommend(desk: State<'_, Desk>) -> Answer<Vec<view::Recommended>> {
    desk.recommend()
}

#[tauri::command(async)]
fn start_project_file(desk: State<'_, Desk>, import: bool) -> Answer<Vec<String>> {
    desk.start_project_file(import)
}

#[tauri::command(async)]
fn recent(desk: State<'_, Desk>) -> Vec<String> {
    desk.recent()
}

#[tauri::command(async)]
fn open_recent(desk: State<'_, Desk>, path: String) -> Answer<()> {
    desk.open_recent(&path)
}

/// Shows a skill's folder in the file manager. The page names a skill, not a
/// folder.
#[tauri::command(async)]
fn reveal(app: AppHandle, desk: State<'_, Desk>, name: String) -> Answer<()> {
    let folder = desk.folder(&name)?;
    let opener = app.opener();
    opener
        .reveal_item_in_dir(folder)
        .map_err(|error| error.to_string())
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
fn mark_safe(desk: State<'_, Desk>, ids: Vec<String>, safe: bool) -> Answer<()> {
    desk.mark_safe(&ids, safe)
}

#[tauri::command(async)]
fn delete_link(desk: State<'_, Desk>, path: PathBuf) -> Answer<()> {
    desk.delete_link(&path)
}

#[tauri::command(async)]
fn sources(desk: State<'_, Desk>) -> Answer<Vec<Source>> {
    desk.sources()
}

#[tauri::command(async)]
fn look_at(desk: State<'_, Desk>, source: String) -> Answer<Vec<Offer>> {
    desk.look_at(&source)
}

/// Skills in a folder that is chosen in a system dialog. Nothing if the user
/// cancelled.
#[tauri::command(async)]
fn look_in_folder(app: AppHandle, desk: State<'_, Desk>) -> Answer<Option<Vec<Offer>>> {
    let Some(folder) = app.dialog().file().blocking_pick_folder() else {
        return Ok(None);
    };
    let folder = folder.into_path().map_err(|error| error.to_string())?;
    desk.look_in(&folder).map(Some)
}

/// Ends what is being downloaded for the user.
#[tauri::command]
fn stop(desk: State<'_, Desk>) -> bool {
    desk.stop.stop()
}

/// The same for an archive with skills.
#[tauri::command(async)]
fn look_in_file(app: AppHandle, desk: State<'_, Desk>) -> Answer<Option<Vec<Offer>>> {
    let dialog = app.dialog().file();
    let dialog = dialog.add_filter("Skills", &["skill", "zip", "gz", "tgz"]);
    let Some(file) = dialog.blocking_pick_file() else {
        return Ok(None);
    };
    let file = file.into_path().map_err(|error| error.to_string())?;
    desk.look_in(&file).map(Some)
}

/// Starts a skill in a folder that is chosen in a system dialog, and shows it.
#[tauri::command(async)]
fn create_skill(
    app: AppHandle,
    desk: State<'_, Desk>,
    name: String,
    description: String,
) -> Answer<Option<Vec<Offer>>> {
    own::check_name(&name)?;
    let Some(parent) = app.dialog().file().blocking_pick_folder() else {
        return Ok(None);
    };
    let parent = parent.into_path().map_err(|error| error.to_string())?;
    let (folder, offers) = desk.create(&parent, &name, &description)?;
    app.opener()
        .reveal_item_in_dir(folder)
        .map_err(|error| error.to_string())?;
    Ok(Some(offers))
}

/// Makes a plugin in a folder that is chosen in a system dialog, and shows it.
#[tauri::command(async)]
fn make_plugin(
    app: AppHandle,
    desk: State<'_, Desk>,
    recipe: PluginRecipe,
) -> Answer<Option<MadePlugin>> {
    own::check_name(&recipe.name)?;
    let Some(parent) = app.dialog().file().blocking_pick_folder() else {
        return Ok(None);
    };
    let parent = parent.into_path().map_err(|error| error.to_string())?;
    let made = desk.make_plugin(&parent, recipe)?;
    app.opener()
        .reveal_item_in_dir(&made.folder)
        .map_err(|error| error.to_string())?;
    Ok(Some(made))
}

#[tauri::command(async)]
fn review(desk: State<'_, Desk>, id: String) -> Answer<Offer> {
    desk.review(&id)
}

#[tauri::command(async)]
fn dismiss(desk: State<'_, Desk>, id: String) -> Answer<()> {
    desk.dismiss(&id)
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
fn apply(desk: State<'_, Desk>, id: u32, allow_critical: bool, also: Vec<String>) -> Answer<()> {
    desk.apply(id, allow_critical, &also)
}

#[tauri::command(async)]
fn relations(desk: State<'_, Desk>) -> Answer<Vec<Relation>> {
    desk.relations()
}

#[tauri::command(async)]
fn discover(desk: State<'_, Desk>, query: Query) -> Answer<Shelf> {
    desk.discover(&query)
}

#[tauri::command(async)]
fn whole_list(desk: State<'_, Desk>) -> Answer<()> {
    desk.whole_list()
}

#[tauri::command(async)]
fn adopt_exact(desk: State<'_, Desk>) -> Answer<Adopted> {
    desk.adopt_exact()
}

#[tauri::command(async)]
fn discard(desk: State<'_, Desk>) {
    desk.discard();
}

#[tauri::command(async)]
fn check_upkeep(desk: State<'_, Desk>) -> Answer<UpkeepView> {
    desk.check_upkeep()
}

#[tauri::command(async)]
fn servers(desk: State<'_, Desk>) -> Answer<Servers> {
    desk.servers()
}

#[tauri::command(async)]
fn discover_servers(desk: State<'_, Desk>, query: ServerQuery) -> Answer<ServerShelf> {
    desk.discover_servers(&query)
}

#[tauri::command(async)]
fn whole_server_list(desk: State<'_, Desk>) -> Answer<()> {
    desk.whole_server_list()
}

/// Its places are checked: they can only be below the home folder or the
/// project.
#[tauri::command(async)]
fn add_own_agent(
    desk: State<'_, Desk>,
    name: String,
    skills: Option<String>,
    project_skills: Option<String>,
    servers: Option<String>,
    project_servers: Option<String>,
    variables: bool,
) -> Answer<()> {
    desk.add_own_agent(OwnAgent {
        id: OwnAgent::id_of(&name),
        name,
        skills,
        project_skills,
        servers,
        project_servers,
        variables,
    })
}

#[tauri::command(async)]
fn remove_own_agent(desk: State<'_, Desk>, id: String) -> Answer<()> {
    desk.remove_own_agent(&id)
}

/// Nothing if the user chose no file. The system has asked before replacing one.
#[tauri::command(async)]
fn save_setup(app: AppHandle, desk: State<'_, Desk>) -> Answer<Option<SetupSaved>> {
    let dialog = app.dialog().file().set_file_name("prowess-setup.tar.gz");
    let dialog = dialog.add_filter("Setup", &["gz", "tgz"]);
    let Some(file) = dialog.blocking_save_file() else {
        return Ok(None);
    };
    let file = file.into_path().map_err(|error| error.to_string())?;
    desk.save_setup(&setup::with_ending(file)).map(Some)
}

/// One set of the account, in a file for somebody else.
#[tauri::command(async)]
fn share_set(app: AppHandle, desk: State<'_, Desk>, name: String) -> Answer<Option<SetupSaved>> {
    let dialog = app.dialog().file().set_file_name("prowess-set.tar.gz");
    let dialog = dialog.add_filter("Set", &["gz", "tgz"]);
    let Some(file) = dialog.blocking_save_file() else {
        return Ok(None);
    };
    let file = file.into_path().map_err(|error| error.to_string())?;
    desk.share_set(&name, &setup::with_ending(file)).map(Some)
}

#[tauri::command(async)]
fn setup_file(app: AppHandle, desk: State<'_, Desk>) -> Answer<Option<SetupPlanView>> {
    let dialog = app
        .dialog()
        .file()
        .add_filter("Setup", &["gz", "tgz", "zip"]);
    let Some(file) = dialog.blocking_pick_file() else {
        return Ok(None);
    };
    let file = file.into_path().map_err(|error| error.to_string())?;
    desk.plan_setup_from(&file).map(Some)
}

#[tauri::command(async)]
fn setup_folder(app: AppHandle, desk: State<'_, Desk>) -> Answer<Option<SetupPlanView>> {
    let Some(folder) = app.dialog().file().blocking_pick_folder() else {
        return Ok(None);
    };
    let folder = folder.into_path().map_err(|error| error.to_string())?;
    desk.plan_setup_from(&folder).map(Some)
}

#[tauri::command(async)]
fn setup_at(desk: State<'_, Desk>, address: String) -> Answer<SetupPlanView> {
    desk.plan_setup_at(&address)
}

#[tauri::command(async)]
fn load_setup(desk: State<'_, Desk>, id: u32, allow_critical: bool) -> Answer<()> {
    desk.load_setup(id, allow_critical)
}

#[tauri::command(async)]
fn guides(desk: State<'_, Desk>) -> Answer<Guides> {
    desk.guides()
}

#[tauri::command(async)]
fn guide_text(desk: State<'_, Desk>, name: String) -> Answer<GuideText> {
    desk.guide_text(&name)
}

#[tauri::command(async)]
fn save_guide(
    desk: State<'_, Desk>,
    name: String,
    text: String,
    seen: Option<String>,
    also: Vec<String>,
) -> Answer<()> {
    desk.save_guide(&name, &text, seen.as_deref(), &also)
}

#[tauri::command(async)]
fn compare_guides(desk: State<'_, Desk>, one: String, other: String) -> Answer<Vec<DiffLine>> {
    desk.compare_guides(&one, &other)
}

#[tauri::command(async)]
fn plan_guide(desk: State<'_, Desk>, name: String) -> Answer<GuidePlan> {
    desk.plan_guide(&name)
}

#[tauri::command(async)]
fn share_guide(desk: State<'_, Desk>, id: u32) -> Answer<()> {
    desk.share_guide(id)
}

#[tauri::command(async)]
fn undo_guide(desk: State<'_, Desk>, id: u64) -> Answer<()> {
    desk.undo_guide(id)
}

#[tauri::command(async)]
fn sets(desk: State<'_, Desk>) -> Answer<Sets> {
    desk.sets()
}

#[tauri::command(async)]
fn save_set(
    desk: State<'_, Desk>,
    before: Option<String>,
    name: String,
    members: Vec<MemberView>,
) -> Answer<()> {
    desk.save_set(before.as_deref(), &name, members)
}

#[tauri::command(async)]
fn delete_set(desk: State<'_, Desk>, name: String) -> Answer<()> {
    desk.delete_set(&name)
}

#[tauri::command(async)]
fn plan_set(desk: State<'_, Desk>, name: String, switch: SetSwitch) -> Answer<SetPlanView> {
    desk.plan_set(&name, switch)
}

#[tauri::command(async)]
fn apply_set(desk: State<'_, Desk>, id: u32, allow_critical: bool) -> Answer<()> {
    desk.apply_set(id, allow_critical)
}

#[tauri::command(async)]
fn report(app: AppHandle, desk: State<'_, Desk>) -> Answer<String> {
    desk.report(&app.package_info().version.to_string())
}

/// Opens an empty form for a bug. What goes into it is up to the user.
#[tauri::command(async)]
fn open_bug_form(app: AppHandle) -> Answer<()> {
    let form = "https://github.com/fabwaseem/prowess/issues/new?template=bug.yml";
    let opened = app.opener().open_url(form, None::<&str>);
    opened.map_err(|error| error.to_string())
}

/// Opens the source of a server on GitHub.
#[tauri::command(async)]
fn open_server_page(app: AppHandle, desk: State<'_, Desk>, name: &str) -> Answer<()> {
    let opened = app.opener().open_url(desk.server_page(name)?, None::<&str>);
    opened.map_err(|error| error.to_string())
}

#[tauri::command(async)]
fn look_at_server(desk: State<'_, Desk>, name: &str) -> Answer<ServerOffer> {
    desk.look_at_server(name)
}

#[tauri::command(async)]
fn understand_server(text: &str) -> Answer<Vec<ServerDraft>> {
    servers::drafts(text)
}

#[tauri::command(async)]
fn plan_server(desk: State<'_, Desk>, request: ServerRequest) -> Answer<ServerPlanView> {
    desk.plan_server(request)
}

#[tauri::command(async)]
fn plan_servers(
    desk: State<'_, Desk>,
    requests: Vec<ServerRequest>,
) -> (Vec<ServerPlanView>, Vec<String>) {
    desk.plan_servers(requests)
}

#[tauri::command(async)]
fn apply_server(
    desk: State<'_, Desk>,
    id: u32,
    allow_critical: bool,
    also: Vec<String>,
) -> Answer<()> {
    desk.apply_server(id, allow_critical, &also)
}

#[tauri::command(async)]
fn move_keys(desk: State<'_, Desk>, name: &str, back: bool) -> Answer<()> {
    desk.move_keys(name, back)
}

#[tauri::command(async)]
fn safe_keys(desk: State<'_, Desk>) -> Answer<Vec<SafeKeys>> {
    desk.safe_keys()
}

#[tauri::command(async)]
fn forget_keys(desk: State<'_, Desk>, place: &str) -> Answer<()> {
    desk.forget_keys(place)
}

#[tauri::command(async)]
fn undo_server(desk: State<'_, Desk>) -> Answer<String> {
    desk.undo_server()
}

#[tauri::command(async)]
fn plan_trial(desk: State<'_, Desk>, name: &str, agent: &str, path: &str) -> Answer<TrialPlanView> {
    desk.plan_trial(name, agent, path)
}

#[tauri::command(async)]
fn hooks(desk: State<'_, Desk>) -> Answer<hooks::Hooks> {
    desk.hooks()
}

#[tauri::command(async)]
fn costs(desk: State<'_, Desk>, agents: Vec<String>) -> Answer<Vec<CostView>> {
    desk.costs(&agents)
}

/// Runs the server, which can take a minute.
#[tauri::command(async)]
fn try_server(desk: State<'_, Desk>, id: u32, allow_critical: bool) -> Answer<TrialView> {
    desk.try_server(id, allow_critical)
}

#[tauri::command(async)]
fn plugins(desk: State<'_, Desk>) -> Answer<Plugins> {
    desk.plugins()
}

#[tauri::command(async)]
fn plugin_signs(desk: State<'_, Desk>) -> Answer<Vec<PluginSigns>> {
    desk.plugin_signs()
}

#[tauri::command(async)]
fn discover_plugins(desk: State<'_, Desk>, query: PluginQuery) -> PluginShelf {
    desk.discover_plugins(&query)
}

#[tauri::command(async)]
fn plan_plugin(desk: State<'_, Desk>, request: PluginRequest) -> Answer<PluginPlanView> {
    desk.plan_plugin(request)
}

#[tauri::command(async)]
fn plan_plugins(
    desk: State<'_, Desk>,
    requests: Vec<PluginRequest>,
) -> (Vec<PluginPlanView>, Vec<String>) {
    desk.plan_plugins(requests)
}

#[tauri::command(async)]
fn apply_plugin(desk: State<'_, Desk>, id: u32, allow_critical: bool) -> Answer<Vec<String>> {
    desk.apply_plugin(id, allow_critical)
}

#[tauri::command(async)]
fn reveal_plugin(app: AppHandle, desk: State<'_, Desk>, agent: &str, id: &str) -> Answer<()> {
    let folder = desk.plugin_folder(agent, id)?;
    let shown = app.opener().reveal_item_in_dir(folder);
    shown.map_err(|error| error.to_string())
}

/// Opens the page where people manage the connectors of their account.
#[tauri::command(async)]
fn open_connectors(app: AppHandle, agent: &str) -> Answer<()> {
    let page = plugins::connectors_page(agent).ok_or("this agent has no such page")?;
    let opened = app.opener().open_url(page, None::<&str>);
    opened.map_err(|error| error.to_string())
}

fn main() {
    let cwd = std::env::current_dir().unwrap_or_default();
    let Some(engine) = Engine::from_environment(&cwd) else {
        eprintln!("could not find your home folder");
        std::process::exit(1);
    };
    let result = tauri::Builder::default()
        // The first of all, so that a second start does nothing else.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            link::show(app);
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Desk::new(engine))
        .setup(|app| {
            link::set_up(app.handle());
            Ok(update::set_up(app.handle())?)
        })
        .invoke_handler(tauri::generate_handler![
            dress_window,
            update::app_info,
            update::fetch_update,
            update::install_update,
            licences,
            choose_project,
            close_project,
            overview,
            details,
            read_file,
            scan,
            inspect,
            glance,
            read_inspected,
            compare,
            news,
            project,
            start_project_file,
            recommend,
            recent,
            open_recent,
            reveal,
            updates,
            rules,
            choose_agents,
            health,
            delete_link,
            mark_safe,
            sources,
            look_at,
            look_in_folder,
            look_in_file,
            stop,
            report,
            link::take_link,
            labels::labels,
            labels::set_label,
            labels::search_installed,
            add_own_agent,
            remove_own_agent,
            save_setup,
            share_set,
            setup_file,
            setup_folder,
            setup_at,
            load_setup,
            guides,
            guide_text,
            save_guide,
            compare_guides,
            plan_guide,
            share_guide,
            undo_guide,
            sets,
            save_set,
            delete_set,
            plan_set,
            apply_set,
            open_bug_form,
            create_skill,
            make_plugin,
            review,
            dismiss,
            forget_source,
            plan,
            apply,
            discard,
            relations,
            discover,
            whole_list,
            adopt_exact,
            servers,
            check_upkeep,
            discover_servers,
            whole_server_list,
            look_at_server,
            open_server_page,
            understand_server,
            plan_server,
            plan_servers,
            apply_server,
            undo_server,
            move_keys,
            safe_keys,
            forget_keys,
            plan_trial,
            try_server,
            costs,
            hooks,
            opinion::models,
            opinion::question,
            opinion::opinion,
            writing::own_text,
            writing::check_text,
            writing::save_text,
            writing::plan_skill_test,
            writing::test_skill,
            kept::kept,
            kept::kept_text,
            kept::traces,
            plugins,
            plugin_signs,
            discover_plugins,
            plan_plugin,
            plan_plugins,
            apply_plugin,
            reveal_plugin,
            open_connectors
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("could not open the window: {error}");
        std::process::exit(1);
    }
}
