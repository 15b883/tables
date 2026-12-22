fn main() {
    #[cfg(unix)]
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        return tables::serve_mcp();
    }
    tables::start();
}
