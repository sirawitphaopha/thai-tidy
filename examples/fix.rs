//! Read text from standard input, print the fixed text, then list the repairs.
//!
//! ```text
//! echo "เเม่นำ้" | cargo run --example fix
//! echo '"ไปๆ มาๆ..."' | cargo run --example fix -- --novel
//! ```

use std::io::{self, Read};
use thai_tidy::{normalize_report, Options};

fn main() -> io::Result<()> {
    let novel = std::env::args().any(|a| a == "--novel");
    let options = if novel {
        Options::novel()
    } else {
        Options::new()
    };

    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;

    let (fixed, fixes) = normalize_report(&input, options);
    print!("{fixed}");

    if fixes.is_empty() {
        eprintln!("\nไม่มีจุดต้องแก้ (nothing to fix)");
    } else {
        eprintln!("\nแก้ไป {} จุด ({} fixes):", fixes.len(), fixes.len());
        for fix in fixes {
            eprintln!(
                "  ตำแหน่ง {:>5}  {:?} ({:?})",
                fix.char_index,
                fix.kind,
                fix.kind.level()
            );
        }
    }
    Ok(())
}
