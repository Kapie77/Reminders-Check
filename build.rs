// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");

    #[cfg(windows)]
    {
        if std::path::Path::new("assets/icon.ico").exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/icon.ico");
            res.set("ProductName", "Reminders Check");
            res.set("FileDescription", "Reminders Check - lembretes recorrentes");
            res.set(
                "LegalCopyright",
                "Copyright (C) 2026 Kapie77 - GPL-3.0-or-later",
            );
            if let Err(err) = res.compile() {
                println!("cargo:warning=falha ao compilar recursos do Windows: {err}");
            }
        }
    }
}
