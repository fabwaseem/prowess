// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

use clap::builder::styling::{AnsiColor, Styles};
use clap::{Args, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use prowess_audit::Severity;
use std::path::PathBuf;

const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Green.on_default().bold())
    .usage(AnsiColor::Green.on_default().bold())
    .literal(AnsiColor::Cyan.on_default().bold())
    .placeholder(AnsiColor::Cyan.on_default());

/// Manage the skills, MCP servers and plugins of AI coding agents.
#[derive(Debug, Parser)]
#[command(name = "prowess", version, styles = STYLES, arg_required_else_help = true)]
#[command(
    after_help = "Exit codes: 0 ok, 1 failed, 2 wrong usage, 3 approval needed, \
4 security finding, 5 something differs or is out of date"
)]
pub struct Cli {
    #[command(flatten)]
    pub global: GlobalArgs,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Args)]
pub struct GlobalArgs {
    /// Print one JSON document instead of text
    #[arg(long, global = true)]
    pub json: bool,
    /// Print only results and errors
    #[arg(short, long, global = true, conflicts_with = "verbose")]
    pub quiet: bool,
    /// Print more detail
    #[arg(short, long, global = true)]
    pub verbose: bool,
}

#[derive(Debug, Default, Args)]
pub struct ScopeArg {
    /// Use your user account instead of the current project
    #[arg(short, long)]
    pub global: bool,
}

#[derive(Debug, Default, Args)]
pub struct ChangeArgs {
    #[command(flatten)]
    pub scope: ScopeArg,
    /// Do not ask for confirmation
    #[arg(short, long)]
    pub yes: bool,
    /// Show what would happen and stop
    #[arg(long)]
    pub dry_run: bool,
    /// Replace edited or unmanaged copies, keeping a backup for rollback
    #[arg(long)]
    pub force: bool,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// New here? Show what your agents have, what stands out, and what to do next
    Start,
    /// Show what helps to understand a bug, without names, folders or anything private
    Report,
    /// Turn skills, MCP servers and plugins on and off together
    ///
    /// A set is a name for some of what you have. `only` turns one set on, and
    /// off what just the other sets have. Whatever is in no set stays as it is.
    #[command(after_help = "Examples:
  prowess set create writing --skills docx,pdf --servers notion
  prowess set create now --current
  prowess set only writing --global")]
    Set {
        #[command(subcommand)]
        command: Option<SetCommand>,
        /// Use your user account instead of the current project
        #[arg(short, long, global = true)]
        global: bool,
    },
    /// Search what is installed, also inside the files
    ///
    /// Looks in skills, MCP servers, plugins, instructions such as AGENTS.md,
    /// and your own tags and notes. All the words have to be in one line.
    Grep {
        #[arg(required = true)]
        words: Vec<String>,
        /// Use your user account instead of the current project
        #[arg(short, long)]
        global: bool,
    },
    /// Mark favourites, and add your own tags and notes
    ///
    /// Only you and Prowess see them. They stay if the thing is removed.
    #[command(after_help = "Examples:
  prowess label --skills pdf,docx --favourite --tag work
  prowess label --servers linear --note \"Only for the shop\"
  prowess label --tagged work")]
    Label(LabelArgs),
    /// See and share what your agents read first, such as AGENTS.md
    ///
    /// Each agent looks for files with other names. This shows which one reads
    /// which, and lets them all know the same.
    #[command(after_help = "Examples:
  prowess instructions
  prowess instructions share AGENTS.md
  prowess instructions compare AGENTS.md CLAUDE.md")]
    Instructions {
        #[command(subcommand)]
        command: Option<InstructionsCommand>,
        /// Use your user account instead of the current project
        #[arg(short, long, global = true)]
        global: bool,
    },
    /// Take everything of your account to another computer
    ///
    /// Skills, MCP servers, plugins, sets and your own instructions go into a
    /// folder or a file. Keys do not.
    #[command(after_help = "Examples:
  prowess setup save my-setup.tar.gz
  prowess setup save ~/dotfiles/prowess    a folder that you keep in git
  prowess setup load my-setup.tar.gz
  prowess setup load me/my-setup           a repository, also a private one")]
    Setup {
        #[command(subcommand)]
        command: SetupCommand,
    },
    /// Start a prowess.toml with the skills and MCP servers that are installed here
    ///
    /// With --import, also with what the apm.yml of Microsoft's APM or the
    /// skills-lock.json of Vercel's skills in this folder asks for. Their files
    /// stay as they are.
    Init {
        /// The agents this project installs for
        #[arg(short, long, value_delimiter = ',')]
        agent: Vec<String>,
        /// Take over apm.yml and skills-lock.json
        #[arg(long)]
        import: bool,
    },
    /// Install skills from a source, or what prowess.toml or prowess.lock lists
    #[command(
        visible_alias = "i",
        after_help = "Examples:
  prowess install anthropics/skills/pdf
  prowess install owner/repo@^1.2 --all --agent claude,codex
  prowess install ./my-skill --global
  prowess install ./downloaded.skill
  prowess install                 what prowess.toml or prowess.lock lists
  prowess install --frozen        the same in CI, without questions"
    )]
    Install(InstallArgs),
    /// Take over skills that `npx skills` or `gh skill` installed
    Adopt {
        /// Only these skills
        names: Vec<String>,
        #[command(flatten)]
        change: ChangeArgs,
        /// Look for older versions through 5,000 commits instead of 100
        #[arg(long)]
        deep: bool,
        /// Go ahead despite critical security findings
        #[arg(long)]
        allow_critical: bool,
    },
    /// Give one agent the skills and MCP servers that another one has
    #[command(
        after_help = "The first agent keeps everything it has.\n\nExample:\n  prowess migrate gemini-cli antigravity --global"
    )]
    Migrate {
        /// The agent that has them
        from: String,
        /// The agent that gets them
        to: String,
        #[command(flatten)]
        change: ChangeArgs,
        /// Go ahead despite critical security findings
        #[arg(long)]
        allow_critical: bool,
    },
    /// Give installed skills to more agents, as they are now
    Give {
        #[arg(required = true)]
        names: Vec<String>,
        /// The agents that get them
        #[arg(short, long, required = true, value_delimiter = ',')]
        agent: Vec<String>,
        #[command(flatten)]
        change: ChangeArgs,
        /// Go ahead despite critical security findings
        #[arg(long)]
        allow_critical: bool,
    },
    /// Take skills away from the agents without forgetting them
    Disable {
        #[arg(required = true)]
        names: Vec<String>,
        #[command(flatten)]
        change: ChangeArgs,
    },
    /// Put disabled skills back
    Enable {
        #[arg(required = true)]
        names: Vec<String>,
        #[command(flatten)]
        change: ChangeArgs,
        /// Go ahead despite critical security findings
        #[arg(long)]
        allow_critical: bool,
    },
    /// Remove installed skills
    #[command(visible_alias = "rm")]
    Remove {
        #[arg(required = true)]
        names: Vec<String>,
        /// Also remove copies that other tools or you have put there
        #[arg(long)]
        all_copies: bool,
        /// Also remove the MCP servers that go with them
        #[arg(long)]
        with_servers: bool,
        #[command(flatten)]
        change: ChangeArgs,
    },
    /// Update skills to the newest version their source allows
    Update {
        /// Only these skills
        names: Vec<String>,
        #[command(flatten)]
        change: ChangeArgs,
        /// Go ahead despite critical security findings
        #[arg(long)]
        allow_critical: bool,
    },
    /// Show which skills have updates
    Outdated {
        names: Vec<String>,
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// List installed skills, and how many MCP servers and plugins there are
    #[command(visible_alias = "ls")]
    List {
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// Show installed skills and the skills they need
    Tree {
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// Show why a skill is installed
    Why {
        name: String,
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// Show everything known about an installed skill
    Info {
        name: String,
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// Look at a source without installing anything
    Inspect {
        /// A repository, a skill in one, or a folder
        source: String,
    },
    /// Check that skills match the lockfile, and MCP servers prowess.toml
    Status {
        /// Every project at or below the current folder
        #[arg(short, long, conflicts_with = "global")]
        recursive: bool,
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// Look for danger signs in skills and MCP servers
    Audit {
        /// An installed skill, a source or a folder; everything installed if omitted
        target: Option<String>,
        /// Lowest severity that makes the command fail
        #[arg(long, default_value = "high", value_name = "SEVERITY")]
        fail_on: SeverityArg,
        /// Also write the results as SARIF, for GitHub code scanning
        #[arg(long, value_name = "FILE")]
        sarif: Option<PathBuf>,
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// Show the commands that agents run by themselves, and check them
    ///
    /// Hooks in the settings of each agent. Those of plugins are shown with
    /// the plugin.
    Hooks {
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// Show what agents have written down by themselves
    ///
    /// Memories, and tasks that they do later. What is only on a server or in
    /// a database is not in it.
    Memories {
        /// Only your user account, not the current project
        #[arg(short, long)]
        global: bool,
    },
    /// Start a server with keys from the system's safe, as agents do
    #[command(name = "with-keys", hide = true)]
    WithKeys {
        place: String,
        #[arg(required = true)]
        names: Vec<String>,
        #[arg(last = true, required = true)]
        program: Vec<std::ffi::OsString>,
    },
    /// Ask a model what it thinks of an installed skill, server or plugin
    ///
    /// Without a name it lists who can be asked: Claude Code, and models of
    /// Ollama on this computer. The model gets no tools. Its answer is an
    /// opinion, and no check.
    Opinion(OpinionArgs),
    /// Look for what is left of something after it was removed
    ///
    /// Searches memories, tasks, hooks, instructions, and what starts with the
    /// computer or a terminal. Changes nothing.
    Traces {
        /// A name, a website, a file: anything it could be spoken of by
        #[arg(required = true)]
        names: Vec<String>,
    },
    /// List everything installed as CycloneDX or SPDX, for other tools
    ///
    /// Such a list, an SBOM, says what is there and where it came from. No
    /// folders and no commands are in it.
    Bom {
        #[arg(long, value_enum, default_value_t = BomFormat::Cyclonedx)]
        format: BomFormat,
        /// Write it to this file
        #[arg(short, long, value_name = "FILE")]
        out: Option<PathBuf>,
        /// Your user account instead of the current project
        #[arg(short, long)]
        global: bool,
    },
    /// Check that installed skills and MCP servers are allowed by the policies
    Policy {
        #[command(flatten)]
        scope: ScopeArg,
        /// Every project at or below the current folder
        #[arg(short, long, conflicts_with = "global")]
        recursive: bool,
    },
    /// Check skill folders against the Agent Skills specification
    Validate {
        #[arg(default_value = ".")]
        paths: Vec<PathBuf>,
    },
    /// Undo a change
    Rollback {
        /// Number from `history`; the latest change if omitted
        id: Option<u64>,
        #[command(flatten)]
        change: ChangeArgs,
    },
    /// List past changes
    History {
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// Find problems, including which copy of a skill each agent uses
    Doctor {
        /// Also delete links to skills that no longer exist
        #[arg(long)]
        fix: bool,
        /// Do not ask for confirmation
        #[arg(short, long)]
        yes: bool,
    },
    /// Show how much each skill, server and plugin adds to what an agent reads at the start
    ///
    /// In a project, what you have for your account counts too, because the
    /// agent reads both. Nothing is started: a server is counted once
    /// `prowess server try` has asked it.
    Context {
        /// Only these agents, instead of all that are on this computer
        #[arg(short, long, value_delimiter = ',')]
        agent: Vec<String>,
        /// Show everything, not only what adds the most
        #[arg(long)]
        all: bool,
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// List supported agents and which are on this computer
    #[command(args_conflicts_with_subcommands = true)]
    Agents {
        #[command(subcommand)]
        command: Option<AgentCommand>,
        /// Install for these when --agent is not given
        #[arg(long, value_name = "AGENTS", value_delimiter = ',')]
        set_default: Vec<String>,
        /// Go back to installing for the agents found on this computer
        #[arg(long, conflicts_with = "set_default")]
        clear_default: bool,
        /// Keep that choice in this project's prowess.toml, for everyone who works on it
        #[arg(long)]
        project: bool,
    },
    /// Find skills, MCP servers and plugins, the most popular first
    #[command(after_help = "Examples:
  prowess discover postgres
  prowess discover --only servers
  prowess discover --trending
  prowess discover review --only skills,plugins --limit 20")]
    Discover {
        /// Only those with all of these words
        words: Vec<String>,
        /// Only these kinds
        #[arg(long, value_enum, value_delimiter = ',')]
        only: Vec<KindArg>,
        /// What has grown the most for its size in the last week counted
        #[arg(long)]
        trending: bool,
        /// Most results to show of each kind
        #[arg(long, default_value_t = 5)]
        limit: usize,
    },
    /// Search the sources of skills you added
    Search {
        #[arg(required = true)]
        words: Vec<String>,
        /// Most results to show
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// List the most installed skills, from skills.sh
    Popular {
        /// Only those with all of these words
        words: Vec<String>,
        /// Most results to show
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Find skills, MCP servers and plugins that fit this project, judging by its own files
    ///
    /// Reads which packages it uses, and looks for them in your sources and in
    /// the public lists. Nothing about the project is sent anywhere.
    Recommend {
        /// Most results to show for each technology
        #[arg(long, default_value_t = 3)]
        limit: usize,
    },
    /// Manage the sources that `search` covers
    #[command(subcommand)]
    Source(SourceCommand),
    /// Delete downloaded repositories, and old backups if asked
    Clean {
        /// Also delete backups, so that only the latest change can be undone
        #[arg(long)]
        backups: bool,
        /// Do not ask for confirmation
        #[arg(short, long)]
        yes: bool,
    },
    /// Start a new skill in a folder of its own
    Create {
        /// Lowercase letters, digits and hyphens, as in `release-notes`
        name: String,
        /// What it does and when an agent should use it
        #[arg(short, long)]
        description: String,
        /// The folder to create it in
        #[arg(long = "in", value_name = "FOLDER", default_value = ".")]
        parent: PathBuf,
    },
    /// Try whether a skill starts when it should, and not when it should not
    ///
    /// Asks Claude Code, which gets the names and descriptions of the skills it
    /// has here and nothing else: no skill is run. It goes online and counts
    /// towards your use.
    #[command(after_help = "Example:
  prowess test invoices --should \"Check this invoice\" --should-not \"Write a poem\"")]
    Test(TestArgs),
    /// Publish a new version of the skills in this git repository
    ///
    /// Checks every skill, writes what is new since the last version, and
    /// tags it. Nothing is sent without --push.
    Publish(PublishArgs),
    /// Prepare a folder of skills for a website, so that others can install them from it
    Pack {
        /// The folder with the skills
        #[arg(default_value = ".")]
        folder: PathBuf,
        /// The root of the website
        #[arg(short, long, value_name = "FOLDER")]
        out: PathBuf,
    },
    /// Let an agent search your sources and suggest skills, over MCP
    #[command(after_help = "An agent starts this itself. For Claude Code:
  claude mcp add prowess -- prowess mcp

The agent cannot install, change or remove anything. What it suggests waits in
`prowess suggestions` until you accept or dismiss it.")]
    Mcp,
    /// Manage the MCP servers of your agents
    #[command(subcommand, visible_alias = "servers")]
    Server(ServerCommand),
    /// Manage the plugins of your agents
    #[command(subcommand, visible_alias = "plugins")]
    Plugin(PluginCommand),
    /// List the skills that agents suggested, and accept or dismiss them
    Suggestions {
        #[command(subcommand)]
        command: Option<SuggestionCommand>,
    },
    /// Let terminals find this program, or no longer. The installer runs this
    #[cfg(windows)]
    #[command(hide = true)]
    Path {
        #[arg(value_enum)]
        action: PathAction,
    },
    /// Print a completion script for your shell
    Completions { shell: Shell },
}

#[cfg(windows)]
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum PathAction {
    Add,
    Remove,
}

#[derive(Debug, Args)]
pub struct InstallArgs {
    /// owner/repo, owner/repo/skill, a git URL, web:example.com, a folder such as ./skill, or an archive such as ./skill.zip
    pub source: Option<String>,
    /// Skills to take from the source
    #[arg(requires = "source")]
    pub skills: Vec<String>,
    /// Take every skill in the source
    #[arg(long, requires = "source", conflicts_with = "skills")]
    pub all: bool,
    /// Agents to install for [default: those chosen with `agents --set-default`, or found on this computer]
    #[arg(short, long, value_delimiter = ',', requires = "source")]
    pub agent: Vec<String>,
    /// Install exactly what the lockfile lists, without asking; fail if there is none
    #[arg(long, conflicts_with_all = ["source", "dry_run"])]
    pub frozen: bool,
    /// Remove skills that prowess.toml does not list
    #[arg(long, conflicts_with_all = ["source", "frozen", "global"])]
    pub prune: bool,
    /// Every project at or below the current folder
    #[arg(short, long, conflicts_with_all = ["source", "global"])]
    pub recursive: bool,
    /// Go ahead despite critical security findings
    #[arg(long)]
    pub allow_critical: bool,
    #[command(flatten)]
    pub change: ChangeArgs,
}

#[derive(Debug, Subcommand)]
pub enum SourceCommand {
    /// Add a repository, or a website such as web:example.com, to the search catalogue
    Add { source: String },
    /// List added sources
    List,
    /// Remove a source from the catalogue; installed skills stay
    Remove { source: String },
    /// Fetch the latest skill lists
    Refresh,
}

#[derive(Debug, Args)]
pub struct LabelArgs {
    #[command(flatten)]
    pub members: SetMembers,
    #[arg(long, conflicts_with = "no_favourite")]
    pub favourite: bool,
    #[arg(long)]
    pub no_favourite: bool,
    /// Add tags
    #[arg(long, value_delimiter = ',')]
    pub tag: Vec<String>,
    /// Take tags away
    #[arg(long, value_delimiter = ',')]
    pub untag: Vec<String>,
    /// Replace the note; an empty one deletes it
    #[arg(long)]
    pub note: Option<String>,
    /// List only what has all of these tags
    #[arg(long, value_delimiter = ',')]
    pub tagged: Vec<String>,
    /// Use your user account instead of the current project
    #[arg(short, long)]
    pub global: bool,
}

impl LabelArgs {
    pub fn says_something(&self) -> bool {
        self.favourite
            || self.no_favourite
            || self.note.is_some()
            || !(self.tag.is_empty() && self.untag.is_empty())
    }
}

#[derive(Debug, Subcommand)]
pub enum SetCommand {
    /// List the sets, and what is on
    List,
    /// Make a set of things that are installed
    Create {
        name: String,
        #[command(flatten)]
        members: SetMembers,
        /// Everything that is turned on now
        #[arg(long)]
        current: bool,
    },
    /// Put more into a set
    Add {
        name: String,
        #[command(flatten)]
        members: SetMembers,
    },
    /// Take something out of a set; it stays installed
    Take {
        name: String,
        #[command(flatten)]
        members: SetMembers,
    },
    /// Forget a set; what is in it stays as it is
    Delete { name: String },
    /// Write a set of your account into a folder or file for somebody else
    ///
    /// Whoever gets it runs `prowess setup load` and sees what is in it first.
    /// Keys are left out. What exists only here is copied as it is.
    #[command(after_help = "Example:
  prowess set share writing writing-set      a folder, to put into a repository
  prowess set share writing writing.tar.gz   one file")]
    Share { name: String, to: PathBuf },
    /// Turn on everything in a set
    On {
        name: String,
        #[command(flatten)]
        approval: ApprovalArgs,
    },
    /// Turn off everything in a set
    Off {
        name: String,
        #[command(flatten)]
        approval: ApprovalArgs,
    },
    /// Turn this set on, and off what only other sets have
    Only {
        name: String,
        #[command(flatten)]
        approval: ApprovalArgs,
    },
}

#[derive(Debug, Subcommand)]
pub enum InstructionsCommand {
    /// List the files, and which agent reads which
    List,
    /// Print one
    Show { file: String },
    /// Show what is different between two
    Compare { one: String, other: String },
    /// Let other agents know what is in one file
    Share {
        file: String,
        /// Only these agents, instead of all that are on this computer
        #[arg(short, long, value_delimiter = ',')]
        agent: Vec<String>,
        #[command(flatten)]
        approval: ApprovalArgs,
    },
    /// Put back what was there before the last change, or before the one named
    Undo {
        change: Option<u64>,
        #[command(flatten)]
        approval: ApprovalArgs,
    },
}

#[derive(Debug, Subcommand)]
pub enum SetupCommand {
    /// Write it to a folder, or to a file that ends with .tar.gz
    Save { path: PathBuf },
    /// Add what is not here yet; nothing that is here is replaced
    Load {
        /// A folder, a file or a repository
        from: String,
        #[command(flatten)]
        approval: ApprovalArgs,
        /// Go ahead despite critical security findings
        #[arg(long)]
        allow_critical: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum AgentCommand {
    /// Describe a program that Prowess does not know, so that it gets skills and MCP servers too
    #[command(after_help = "Example:
  prowess agents add \"My Tool\" --skills ~/.mytool/skills --servers ~/.mytool/mcp.json")]
    Add {
        name: String,
        /// Its folder for skills, below your home folder
        #[arg(long, value_name = "FOLDER")]
        skills: Option<String>,
        /// The same inside a project
        #[arg(long, value_name = "FOLDER")]
        project_skills: Option<String>,
        /// Its JSON file with `mcpServers`, below your home folder
        #[arg(long, value_name = "FILE")]
        servers: Option<String>,
        /// The same inside a project
        #[arg(long, value_name = "FILE")]
        project_servers: Option<String>,
        /// It replaces ${NAME} in that file with the variable
        #[arg(long)]
        variables: bool,
    },
    /// Forget one that you described; its files stay
    Remove { id: String },
}

#[derive(Debug, Args)]
pub struct SetMembers {
    #[arg(long, value_delimiter = ',')]
    pub skills: Vec<String>,
    #[arg(long, value_delimiter = ',')]
    pub servers: Vec<String>,
    /// As in `plugin list`, with or without the marketplace
    #[arg(long, value_delimiter = ',')]
    pub plugins: Vec<String>,
}

#[derive(Debug, Subcommand)]
pub enum SuggestionCommand {
    /// Install what was suggested, after showing the plan
    Accept {
        id: String,
        /// Agents to install for
        #[arg(short, long, value_delimiter = ',')]
        agent: Vec<String>,
        /// Do not ask for confirmation
        #[arg(short, long)]
        yes: bool,
        /// Show what would happen and stop
        #[arg(long)]
        dry_run: bool,
    },
    /// Delete a suggestion
    Dismiss { id: String },
}

#[derive(Debug, Subcommand)]
pub enum ServerCommand {
    /// List the MCP servers of every agent, with signs of danger
    List {
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// Ask whether anybody still looks after your servers
    ///
    /// Asks npm or PyPI about their packages and GitHub about the source, which
    /// tells them the names. Packages that may come from a private index are
    /// left out. `list` and `doctor` then show the answers without asking.
    Check {
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// Search the official MCP registry by name
    Search {
        #[arg(required = true)]
        words: Vec<String>,
        /// Most results to show
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Show what a server in the registry needs
    Show { name: String },
    /// Add a server to one or more agents
    #[command(after_help = "Examples:
  prowess server add io.github.owner/server            from the registry
  prowess server add notes https://example.com/mcp     a website
  prowess server add notes -- npx -y notes-mcp@1.2.0   a program of your choice

Secrets stay out of the agents' files: they are read from environment variables,
unless you give them with --set, --env or --header.")]
    Add(AddServer),
    /// Start a server you have, and see whether it works and what it brings
    ///
    /// Shows its tools and skills with signs of danger, and which skills have
    /// changed since the last time. It uses none of them.
    Try {
        name: String,
        /// The agent whose copy counts, if they differ
        #[arg(short, long)]
        agent: Option<String>,
        /// How long it may take, in seconds
        #[arg(long, default_value_t = 60, value_parser = clap::value_parser!(u64).range(1..=600))]
        timeout: u64,
        /// Do not ask before it is started
        #[arg(short, long)]
        yes: bool,
        /// Start it although it shows a critical sign of danger
        #[arg(long)]
        allow_critical: bool,
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// Give servers that one agent has to other agents
    Share {
        #[arg(required = true)]
        names: Vec<String>,
        /// The agents that get it
        #[arg(short, long, required = true, value_delimiter = ',')]
        agent: Vec<String>,
        /// The agent whose copy counts, if they differ
        #[arg(long, value_name = "AGENT")]
        from: Option<String>,
        #[command(flatten)]
        change: ChangeArgs,
        /// Go ahead despite critical security findings
        #[arg(long)]
        allow_critical: bool,
    },
    /// Remove servers from the agents that have it
    #[command(visible_alias = "rm")]
    Remove {
        #[arg(required = true)]
        names: Vec<String>,
        /// Only from these agents
        #[arg(short, long, value_delimiter = ',')]
        agent: Vec<String>,
        #[command(flatten)]
        change: ChangeArgs,
    },
    /// Turn servers off without removing them, for agents that have a setting for that
    Disable {
        #[arg(required = true)]
        names: Vec<String>,
        /// Only for these agents
        #[arg(short, long, value_delimiter = ',')]
        agent: Vec<String>,
        #[command(flatten)]
        change: ChangeArgs,
    },
    /// Turn servers on again
    Enable {
        #[arg(required = true)]
        names: Vec<String>,
        /// Only for these agents
        #[arg(short, long, value_delimiter = ',')]
        agent: Vec<String>,
        #[command(flatten)]
        change: ChangeArgs,
    },
    /// Move the keys of servers out of the agents' files into the system's safe
    ///
    /// The agent then starts Prowess, which gets the keys from the safe and
    /// starts the server with them. For servers that run on this computer.
    Protect {
        #[arg(required = true)]
        names: Vec<String>,
        /// Only for these agents
        #[arg(short, long, value_delimiter = ',')]
        agent: Vec<String>,
        /// Write the keys into the files again
        #[arg(long)]
        back: bool,
        #[command(flatten)]
        change: ChangeArgs,
    },
    /// List what Prowess has put into the system's safe, without the keys
    Keys {
        /// Delete these from the safe, by the name that this command shows
        #[arg(long, value_name = "PLACE")]
        forget: Option<String>,
        /// Do not ask
        #[arg(short, long)]
        yes: bool,
    },
    /// List the changes to servers that can be undone
    History {
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// Undo a change to a server
    Undo {
        /// Number from `server history`; the latest change if omitted
        id: Option<u64>,
        #[command(flatten)]
        scope: ScopeArg,
    },
}

#[derive(Debug, Args)]
pub struct OpinionArgs {
    pub name: Option<String>,
    /// It is an MCP server
    #[arg(long, conflicts_with = "plugin")]
    pub server: bool,
    /// It is a plugin
    #[arg(long)]
    pub plugin: bool,
    /// Whose, if several agents have different ones
    #[arg(short, long)]
    pub agent: Option<String>,
    /// Who is asked, as listed without a name
    #[arg(long, value_name = "MODEL")]
    pub with: Option<String>,
    /// Do not ask before it is sent
    #[arg(short, long)]
    pub yes: bool,
    #[command(flatten)]
    pub scope: ScopeArg,
}

#[derive(Debug, Args)]
pub struct TestArgs {
    pub name: String,
    /// A request that should start it. Can be given several times
    #[arg(long, value_name = "REQUEST")]
    pub should: Vec<String>,
    /// A request that should not start it. Can be given several times
    #[arg(long, value_name = "REQUEST")]
    pub should_not: Vec<String>,
    /// A JSON file with requests, as `skill-creator` writes it:
    /// `[{"query": "…", "should_trigger": true}]`
    #[arg(long, value_name = "FILE")]
    pub from: Option<PathBuf>,
    /// Ask each of them this often
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u8).range(1..=10))]
    pub times: u8,
    /// Do not ask before it is sent
    #[arg(short, long)]
    pub yes: bool,
    #[command(flatten)]
    pub scope: ScopeArg,
}

#[derive(Debug, Args)]
pub struct PublishArgs {
    /// `patch`, `minor`, `major`, or a version such as 1.2.0
    #[arg(default_value = "patch")]
    pub version: String,
    /// Also send the tag to the remote
    #[arg(long)]
    pub push: bool,
    /// Only show what would be published
    #[arg(long)]
    pub dry_run: bool,
    /// Do not ask for confirmation
    #[arg(short, long)]
    pub yes: bool,
}

#[derive(Debug, Subcommand)]
pub enum PluginCommand {
    /// Make a plugin from skills and MCP servers that are installed here
    ///
    /// Writes a new folder that Claude Code can install, and agents that read
    /// the shared format of agent-plugins.org. Keys are left out.
    #[command(after_help = "Example:
  prowess plugin new writing --description \"How we write\" --skill docs,tone --server notion")]
    New {
        name: String,
        /// What it is for
        #[arg(short, long)]
        description: String,
        #[arg(long, value_delimiter = ',')]
        skill: Vec<String>,
        #[arg(long, value_delimiter = ',')]
        server: Vec<String>,
        /// Your name, or that of your organisation
        #[arg(long)]
        author: Option<String>,
        /// Such as MIT
        #[arg(long)]
        license: Option<String>,
        /// Where the new folder goes
        #[arg(short, long, default_value = ".")]
        out: PathBuf,
        #[command(flatten)]
        scope: ScopeArg,
    },
    /// List the plugins of every agent, and what is in them
    List {
        /// Only of these agents
        #[arg(short, long, value_delimiter = ',')]
        agent: Vec<String>,
    },
    /// Search the plugins that can be installed
    Search {
        words: Vec<String>,
        /// Only for these agents [default: those found on this computer]
        #[arg(short, long, value_delimiter = ',')]
        agent: Vec<String>,
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Show what is in an installed plugin, and its danger signs
    Show {
        /// As in `plugin list`
        id: String,
        /// Whose, if several agents have it
        #[arg(short, long)]
        agent: Option<String>,
    },
    /// Look into a plugin, then let the agent install it
    Install {
        /// A name from `plugin search`, as in name@marketplace
        id: String,
        /// The agent that gets it, if there are several with this name
        #[arg(short, long)]
        agent: Option<String>,
        /// For all your projects, for everybody in this one, or only for you in this one
        #[arg(long, value_enum, default_value_t = ReachArg::User)]
        scope: ReachArg,
        /// Go ahead despite critical security findings
        #[arg(long)]
        allow_critical: bool,
        #[command(flatten)]
        approval: ApprovalArgs,
    },
    /// Turn plugins on
    Enable(PluginArgs),
    /// Turn plugins off without removing them
    Disable(PluginArgs),
    /// Let the agent remove plugins
    Remove(PluginArgs),
    /// Let the agent update plugins
    Update(PluginArgs),
}

#[derive(Debug, Args)]
pub struct PluginArgs {
    /// As in `plugin list`
    #[arg(required = true)]
    pub ids: Vec<String>,
    /// Whose, if several agents have it
    #[arg(short, long)]
    pub agent: Option<String>,
    #[command(flatten)]
    pub approval: ApprovalArgs,
}

#[derive(Debug, Args)]
pub struct ApprovalArgs {
    /// Do not ask for confirmation
    #[arg(short, long)]
    pub yes: bool,
    /// Show what would happen and stop
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ReachArg {
    User,
    Project,
    Local,
}

#[derive(Debug, Default, Args)]
pub struct AddServer {
    /// A name from the registry, an https address, or your name for what follows
    pub what: String,
    /// The address behind that name
    #[arg(conflicts_with_all = ["command", "name"])]
    pub address: Option<String>,
    /// What to call it [default: from the registry or the address]
    #[arg(long)]
    pub name: Option<String>,
    /// Agents that get it [default: those chosen with `agents --set-default`, or found on this computer]
    #[arg(short, long, value_delimiter = ',')]
    pub agent: Vec<String>,
    /// An answer to something the server asks for, as in KEY=value; see `server show`
    #[arg(long, value_name = "KEY=VALUE")]
    pub set: Vec<String>,
    /// A variable for the command after `--`; just KEY to read it from the environment
    #[arg(short, long, value_name = "KEY[=VALUE]")]
    pub env: Vec<String>,
    /// A header for an address, as in \"X-Key: ${MY_KEY}\"
    #[arg(long, value_name = "NAME: VALUE")]
    pub header: Vec<String>,
    /// The address uses the older protocol with server-sent events
    #[arg(long)]
    pub sse: bool,
    /// Use the package with this place in `server show`, if there are several
    #[arg(long, value_name = "NUMBER", default_value_t = 1)]
    pub option: usize,
    /// Go ahead despite critical security findings
    #[arg(long)]
    pub allow_critical: bool,
    #[command(flatten)]
    pub change: ChangeArgs,
    /// The command that starts it
    #[arg(last = true)]
    pub command: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum KindArg {
    Skills,
    Servers,
    Plugins,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum BomFormat {
    /// CycloneDX 1.6
    Cyclonedx,
    /// SPDX 2.3
    Spdx,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum SeverityArg {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl From<SeverityArg> for Severity {
    fn from(value: SeverityArg) -> Self {
        match value {
            SeverityArg::Info => Self::Info,
            SeverityArg::Low => Self::Low,
            SeverityArg::Medium => Self::Medium,
            SeverityArg::High => Self::High,
            SeverityArg::Critical => Self::Critical,
        }
    }
}

impl Command {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Report => "report",
            Self::Set { .. } => "set",
            Self::Hooks { .. } => "hooks",
            Self::Memories { .. } => "memories",
            Self::Test(_) => "test",
            Self::Publish(_) => "publish",
            Self::Opinion(_) => "opinion",
            Self::Traces { .. } => "traces",
            Self::WithKeys { .. } => "with-keys",
            Self::Bom { .. } => "bom",
            Self::Grep { .. } => "grep",
            Self::Label(_) => "label",
            Self::Setup { .. } => "setup",
            Self::Instructions { .. } => "instructions",
            Self::Init { .. } => "init",
            Self::Tree { .. } => "tree",
            Self::Why { .. } => "why",
            Self::Install(_) => "install",
            Self::Adopt { .. } => "adopt",
            Self::Migrate { .. } => "migrate",
            Self::Give { .. } => "give",
            Self::Disable { .. } => "disable",
            Self::Enable { .. } => "enable",
            Self::Remove { .. } => "remove",
            Self::Update { .. } => "update",
            Self::Outdated { .. } => "outdated",
            Self::List { .. } => "list",
            Self::Info { .. } => "info",
            Self::Inspect { .. } => "inspect",
            Self::Status { .. } => "status",
            Self::Audit { .. } => "audit",
            Self::Policy { .. } => "policy",
            Self::Validate { .. } => "validate",
            Self::Rollback { .. } => "rollback",
            Self::History { .. } => "history",
            Self::Doctor { .. } => "doctor",
            Self::Agents { .. } => "agents",
            Self::Context { .. } => "context",
            Self::Recommend { .. } => "recommend",
            Self::Discover { .. } => "discover",
            Self::Search { .. } => "search",
            Self::Popular { .. } => "popular",
            Self::Source(_) => "source",
            Self::Clean { .. } => "clean",
            Self::Create { .. } => "create",
            Self::Pack { .. } => "pack",
            Self::Mcp => "mcp",
            Self::Server(_) => "server",
            Self::Plugin(_) => "plugin",
            Self::Suggestions { .. } => "suggestions",
            #[cfg(windows)]
            Self::Path { .. } => "path",
            Self::Completions { .. } => "completions",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Cli;
    use clap::{Command, CommandFactory};
    use std::fmt::Write;

    fn describe(command: &mut Command, before: &str, text: &mut String) {
        let name = format!("{before} {}", command.get_name());
        let is_shown = |one: &Command| !one.is_hide_set() && one.get_name() != "help";
        // `agents` is a command, and has some below it.
        if !command.is_subcommand_required_set() {
            // Every command has these, so they are named once at the top.
            let common = ["json", "quiet", "verbose", "help"];
            let mut command = command.clone().mut_args(|arg| {
                let is_common = common.contains(&arg.get_id().as_str());
                if is_common { arg.hide(true) } else { arg }
            });
            let help = command.render_long_help().to_string();
            let help = help.replace("prowess.exe", "prowess");
            let lines: Vec<_> = help.trim().lines().map(str::trim_end).collect();
            // The first line says what it does, without a full stop.
            let (first, rest) = lines.split_first().unwrap();
            write!(text, "\n## `{}`\n\n{first}.\n", name.trim()).unwrap();
            write!(text, "\n```text\n{}\n```\n", rest.join("\n").trim()).unwrap();
        }
        for one in command.get_subcommands_mut().filter(|one| is_shown(one)) {
            describe(one, &name, text);
        }
    }

    /// The page is made from what `--help` says, so it is never wrong.
    #[test]
    fn the_page_with_all_commands_is_current() {
        let mut command = Cli::command().term_width(90);
        command.build();
        let mut text = String::from(
            "# Commands\n\nWhat `prowess help <command>` says about each one. This page is made from the program itself.\n\nEvery command also takes `--json` (print one JSON document instead of text), `--quiet` (only results and errors) and `--verbose` (more detail).\n",
        );
        describe(&mut command, "", &mut text);
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/COMMANDS.md");
        if std::env::var_os("UPDATE_DOCS").is_some() {
            std::fs::write(path, &text).unwrap();
        }
        let there = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        // `path` is there only on Windows.
        let plain = |text: &str| -> Vec<String> {
            let parts = text.split("\n## ").map(String::from);
            parts
                .filter(|part| !part.starts_with("`prowess path`"))
                .collect()
        };
        assert!(
            plain(&there) == plain(&text),
            "run `UPDATE_DOCS=1 cargo test -p prowess-cli the_page`"
        );
    }
}
