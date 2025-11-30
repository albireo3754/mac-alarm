use alarm::{OpenUrlWorkflow, Workflow};

fn main() {
    let workflow = OpenUrlWorkflow {
        name: "Test YouTube Video".to_string(),
        url: "https://www.youtube.com/watch?v=yQpK8lR0xas&autoplay=1".to_string(),
    };

    match workflow.execute() {
        Ok(_) => println!("\n✓ Workflow test completed successfully"),
        Err(e) => {
            eprintln!("\n❌ Workflow test failed: {}", e);
            std::process::exit(1);
        }
    }
}
