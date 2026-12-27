use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};

use laravel::console::{Console, clap};

/// The files that the application gets. It then owns them: the package itself runs no migration and shows no page.
const MIGRATIONS: [(&str, &str); 2] = [
    (
        "database/migrations/2026_12_26_000000_create_payamak_messages_table.rs",
        include_str!("../database/migrations/2026_12_26_000000_create_payamak_messages_table.rs"),
    ),
    (
        "database/migrations/2026_12_27_000000_add_voice_to_payamak_messages_table.rs",
        include_str!("../database/migrations/2026_12_27_000000_add_voice_to_payamak_messages_table.rs"),
    ),
];
const VIEWS: [(&str, &str); 1] = [("resources/views/payamak/inbox.html", include_str!("inbox.html"))];

#[derive(Clone, Copy, clap::ValueEnum)]
enum What {
    /// The migrations of the table `payamak_messages`.
    Migrations,
    /// The inbox's page.
    Views,
}

/// Copy the migrations of payamak_messages or the inbox's page into your application.
#[derive(clap::Parser)]
#[command(name = "payamak:publish")]
pub(crate) struct Publish {
    what: What,
}

#[laravel::console::command]
impl Publish {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let files: &[(&str, &str)] = match self.what {
            What::Migrations => &MIGRATIONS,
            What::Views => &VIEWS,
        };
        for (path, contents) in files {
            let target = laravel::config().app.base_path.join(path);
            if let Some(directory) = target.parent() {
                fs::create_dir_all(directory)?;
            }
            match OpenOptions::new().write(true).create_new(true).open(&target) {
                Ok(mut file) => {
                    file.write_all(contents.as_bytes())?;
                    console.success(format!("Copied to `{path}`."));
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                    console.warn(format!("`{path}` already exists, so it was left as it is."));
                }
                Err(error) => return Err(error.into()),
            }
        }

        Ok(())
    }
}
