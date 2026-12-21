fn main() {
    println!("cargo:rerun-if-changed=assets/oberon-extended.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/oberon-extended.ico");
        res.set("ProductName", "Oberon Remote Extended");
        res.set("FileDescription", "Oberon Remote Extended (Rust)");
        res.set("CompanyName", "katakishi0 and Oberon Remote contributors");
        res.set(
            "LegalCopyright",
            "Original Oberon Remote by SamsidParty. See LICENSE.",
        );
        res.set("OriginalFilename", "Oberon.Extended.exe");
        res.set_manifest(
            r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">permonitorv2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>"#,
        );
        if let Err(err) = res.compile() {
            println!("cargo:warning=Could not embed Windows resources: {err}");
        }
    }
}
