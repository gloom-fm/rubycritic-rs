//! The files under `generators/html/assets`, which `HtmlReport` copies to
//! `assets/` in the report directory (`FileUtils.cp_r(ASSETS_DIR, Config.root)`).

/// Each asset's path under `assets/` and its contents.
pub const ASSETS: &[(&str, &[u8])] = &[
    ("fonts/Roboto-Medium.ttf", include_bytes!("../../../assets/fonts/Roboto-Medium.ttf")),
    ("fonts/Roboto-Regular.ttf", include_bytes!("../../../assets/fonts/Roboto-Regular.ttf")),
    ("images/logo.png", include_bytes!("../../../assets/images/logo.png")),
    ("javascripts/application.js", include_bytes!("../../../assets/javascripts/application.js")),
    ("stylesheets/application.css", include_bytes!("../../../assets/stylesheets/application.css")),
    ("vendor/fonts/FontAwesome.otf", include_bytes!("../../../assets/vendor/fonts/FontAwesome.otf")),
    ("vendor/fonts/fontawesome-webfont.eot", include_bytes!("../../../assets/vendor/fonts/fontawesome-webfont.eot")),
    ("vendor/fonts/fontawesome-webfont.svg", include_bytes!("../../../assets/vendor/fonts/fontawesome-webfont.svg")),
    ("vendor/fonts/fontawesome-webfont.ttf", include_bytes!("../../../assets/vendor/fonts/fontawesome-webfont.ttf")),
    ("vendor/fonts/fontawesome-webfont.woff", include_bytes!("../../../assets/vendor/fonts/fontawesome-webfont.woff")),
    ("vendor/fonts/fontawesome-webfont.woff2", include_bytes!("../../../assets/vendor/fonts/fontawesome-webfont.woff2")),
    ("vendor/fonts/glyphicons-halflings-regular.eot", include_bytes!("../../../assets/vendor/fonts/glyphicons-halflings-regular.eot")),
    ("vendor/fonts/glyphicons-halflings-regular.svg", include_bytes!("../../../assets/vendor/fonts/glyphicons-halflings-regular.svg")),
    ("vendor/fonts/glyphicons-halflings-regular.ttf", include_bytes!("../../../assets/vendor/fonts/glyphicons-halflings-regular.ttf")),
    ("vendor/fonts/glyphicons-halflings-regular.woff", include_bytes!("../../../assets/vendor/fonts/glyphicons-halflings-regular.woff")),
    ("vendor/fonts/glyphicons-halflings-regular.woff2", include_bytes!("../../../assets/vendor/fonts/glyphicons-halflings-regular.woff2")),
    ("vendor/javascripts/bootstrap.min.js", include_bytes!("../../../assets/vendor/javascripts/bootstrap.min.js")),
    ("vendor/javascripts/jquery.filtertable.min.js", include_bytes!("../../../assets/vendor/javascripts/jquery.filtertable.min.js")),
    ("vendor/javascripts/jquery.min.js", include_bytes!("../../../assets/vendor/javascripts/jquery.min.js")),
    ("vendor/javascripts/jquery.scrollTo.min.js", include_bytes!("../../../assets/vendor/javascripts/jquery.scrollTo.min.js")),
    ("vendor/javascripts/jquery.tablesorter.js", include_bytes!("../../../assets/vendor/javascripts/jquery.tablesorter.js")),
    ("vendor/javascripts/jquery.tablesorter.min.js", include_bytes!("../../../assets/vendor/javascripts/jquery.tablesorter.min.js")),
    ("vendor/javascripts/jquery.timeago.js", include_bytes!("../../../assets/vendor/javascripts/jquery.timeago.js")),
    ("vendor/javascripts/prettify.js", include_bytes!("../../../assets/vendor/javascripts/prettify.js")),
    ("vendor/stylesheets/bootstrap.min.css", include_bytes!("../../../assets/vendor/stylesheets/bootstrap.min.css")),
    ("vendor/stylesheets/font-awesome.min.css", include_bytes!("../../../assets/vendor/stylesheets/font-awesome.min.css")),
    ("vendor/stylesheets/prettify.css", include_bytes!("../../../assets/vendor/stylesheets/prettify.css")),
    ("vendor/stylesheets/prettify.custom_theme.css", include_bytes!("../../../assets/vendor/stylesheets/prettify.custom_theme.css")),
];
