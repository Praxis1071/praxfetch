mod ascii;
mod info;

use clap::Parser;
use colored::Colorize;

#[derive(Parser)]
#[command(
    name = "praxfetch",
    version,
    about = "Fast zero-subprocess Linux system information fetch"
)]
struct Args {
    #[arg(long, help = "Disable ANSI colors")]
    no_color: bool,
}

fn main() {
    let args = Args::parse();
    let no_color = args.no_color || std::env::var_os("NO_COLOR").is_some();
    if no_color {
        colored::control::set_override(false);
    }

    let system = info::collect();
    let logo = ascii::logo(&system.os);
    let packages = system
        .packages
        .count
        .map(|count| {
            if system.packages.manager.is_empty() || system.packages.manager == "unknown" {
                count.to_string()
            } else {
                format!("{count} ({})", system.packages.manager)
            }
        })
        .unwrap_or_else(|| "unknown".to_owned());

    let fields = [
        ("", format!("{}@{}", system.user, system.hostname)),
        ("OS", info::os_label(&system.os)),
        (
            "KERNEL",
            if system.kernel.is_empty() {
                "unknown".to_owned()
            } else {
                system.kernel
            },
        ),
        ("PACKAGES", packages),
        ("SHELL", info::shell(&system.shell, &system.shell_version)),
        ("DESKTOP", system.desktop),
        ("TERMINAL", system.terminal),
        ("CPU", info::cpu(&system.cpu)),
        ("GPU", info::gpu(&system.gpu)),
        ("MEMORY", info::memory(&system.memory)),
        ("DISK", info::disk(&system.disk)),
        ("IP", system.ip_address),
    ];

    let label_width = fields
        .iter()
        .map(|(key, _)| key.chars().count())
        .max()
        .unwrap_or(0);
    let logo_column_width = ascii::logo_width(&logo) + 4;

    for index in 0..logo.len().max(fields.len()) {
        let left = logo.get(index).map(String::as_str).unwrap_or("");
        let right = fields
            .get(index)
            .map(|(key, value)| {
                if key.is_empty() {
                    value.green().bold().to_string()
                } else {
                    let label = format!("{:<width$}", key, width = label_width);
                    format!("{}  {}", label.cyan().bold(), value)
                }
            })
            .unwrap_or_default();

        let logo_part = if left.is_empty() {
            " ".repeat(logo_column_width)
        } else {
            ascii::colorize_logo_line(&ascii::pad_logo_line(left, logo_column_width), &system.os)
        };
        println!("{logo_part}{right}");
    }
}
