//! `zeron server`: explicit owned-server enrollment, live session access and
//! per-project workspace grants. Only the command shape lives here, so both
//! the CLI binary and the desktop app's helper parse it identically; the work
//! runs in the engine binary (`apps/zeron/src/servers.rs`).

use std::path::PathBuf;

use clap::Subcommand;

#[derive(Subcommand)]
pub enum ServerCommand {
    /// Verify an engine over SSH, then save a named enrollment (never its token).
    Add {
        name: String,
        /// An existing SSH host alias or USER@HOST. Host keys must already be trusted.
        host: String,
        /// Local owner-only file containing the REMOTE engine's current IPC bearer.
        #[arg(long, value_name = "REMOTE_IPC_TOKEN_FILE")]
        remote_ipc_token_file: PathBuf,
        #[arg(long, default_value_t = 22)]
        ssh_port: u16,
        #[arg(long, default_value_t = crate::DEFAULT_IPC_PORT)]
        ipc_port: u16,
        #[arg(long)]
        known_hosts: Option<PathBuf>,
        #[arg(long)]
        identity: Option<PathBuf>,
    },
    /// List saved servers without making any network connection.
    List,
    /// Verify a saved server is reachable and still has the enrolled identity.
    Status { name: String },
    /// Read a saved server's current agent sessions, then disconnect.
    Sessions { name: String },
    /// Maintain a live session monitor. Ctrl-C or removing the enrollment disconnects.
    Connect { name: String },
    /// Disconnect live monitors without forgetting the server or deleting keys.
    Disconnect { name: String },
    /// Remove local enrollment and disconnect live monitors; does not delete SSH keys.
    Remove { name: String },
    /// Create a workspace grant: a bearer bound to one project space.
    GrantAdd {
        /// Grant name: [A-Za-z0-9._-], max 64 chars.
        #[arg(long)]
        name: String,
        /// Space id the grant may reach (from the Spaces registry).
        #[arg(long)]
        space: String,
    },
    /// List workspace grants without printing their bearer secrets.
    GrantList,
    /// Revoke workspace grants by name (repeat --name for several grants).
    GrantRevoke {
        #[arg(long = "name")]
        names: Vec<String>,
    },
}
