use crate::builtins;

#[derive(PartialEq, Eq)]
pub enum Action { Continue, Exit }

pub fn run(argv: &[String]) -> std::io::Result<Action> {
    let cmd = argv[0].as_str();
    let args = &argv[1..];

    match cmd {
        "exit"  => Ok(Action::Exit),
        "help"  => { builtins::help::run(); Ok(Action::Continue) } // ← جديد
        "echo"  => { builtins::echo::run(args); Ok(Action::Continue) }
        "pwd"   => { builtins::pwd::run()?; Ok(Action::Continue) }
        "cd"    => { builtins::cd::run(args); Ok(Action::Continue) }
        "ls"    => { builtins::ls::run(args)?; Ok(Action::Continue) }
        "cat"   => { builtins::cat::run(args)?; Ok(Action::Continue) }
        "cp"    => { builtins::cp::run(args)?; Ok(Action::Continue) }
        "rm"    => { builtins::rm::run(args)?; Ok(Action::Continue) }
        "mv"    => { builtins::mv::run(args)?; Ok(Action::Continue) }
        "mkdir" => { builtins::mkdir::run(args)?; Ok(Action::Continue) }
        _       => { println!("Command '{}' not found", cmd); Ok(Action::Continue) }
    }
}
