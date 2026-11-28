fn main() {
    let _folder = rfd::FileDialog::new().set_title("Add a folder of music");
    let _import = rfd::FileDialog::new()
        .set_title("Import podcast subscriptions")
        .add_filter("OPML", &["opml", "xml"]);
    let _export = rfd::FileDialog::new()
        .set_title("Export podcast subscriptions")
        .set_file_name("ztunes-podcasts.opml")
        .add_filter("OPML", &["opml"]);
}
