use anyhow::Result;

fn main() -> Result<()> {
    seawtr::run("playground/seawtr_src/", "playground/c_src/")
}
