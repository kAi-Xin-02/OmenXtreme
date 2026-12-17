fn main() {
    println!("cargo:rerun-if-changed=falcon.ico");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let rc = out.join("icon.rc");
    std::fs::write(
        &rc,
        r#"1 ICON "falcon.ico"
1 VERSIONINFO
FILEVERSION 3,4,0,0
PRODUCTVERSION 3,4,0,0
FILETYPE 1
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "FileDescription", "Omen Xtreme\0"
   VALUE "ProductName", "Omen Xtreme\0"
   VALUE "OriginalFilename", "OmenXtreme.exe\0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#,
    )
    .unwrap();
    let obj = out.join("icon.o");
    assert!(
        std::process::Command::new("windres")
            .arg(&rc)
            .arg(&obj)
            .status()
            .unwrap()
            .success()
    );
    println!("cargo:rustc-link-arg={}", obj.display());
}
