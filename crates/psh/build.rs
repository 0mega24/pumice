//! Compiles the embedded Lua that a start can load to bytecode.

use std::error::Error;
use std::io::{self, Write};
use std::path::PathBuf;
use std::{env, fs};

use mlua::Lua;

fn main() -> Result<(), Box<dyn Error>> {
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?);
    let lua = Lua::new();
    let mut chunks: Vec<_> =
        [("prelude", "=psh"), ("plugin", "=psh.plugin"), ("loader", "=psh.loader")]
            .map(|(file, name)| (PathBuf::from(format!("src/{file}.lua")), name.to_owned()))
            .into();
    // The chunk of an integration has its name.
    for entry in fs::read_dir("integrations")? {
        let path = entry?.path();
        let name = format!("={}", path.file_stem().ok_or("no file name")?.display());
        chunks.push((path, name));
    }
    let mut stdout = io::stdout();
    writeln!(stdout, "cargo::rerun-if-changed=integrations")?;
    for (path, name) in chunks {
        writeln!(stdout, "cargo::rerun-if-changed={}", path.display())?;
        let code = lua.load(fs::read(&path)?).set_name(name).into_function()?;
        let file = path.with_extension("luac");
        // The debug information has the chunk name and the lines that errors name.
        fs::write(out.join(file.file_name().ok_or("no file name")?), code.dump(false))?;
    }
    Ok(())
}
