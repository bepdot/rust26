trait Command {
    fn get_name(&self) -> &str;
    fn exec(&mut self, args: &[&str]);
}


struct PingCommand {}
struct CountCommand {}
struct TimesCommand {
    count: u32
}
struct EchoCommand {}


impl Command for PingCommand {
    fn get_name(&self) -> &str {
        "ping"
    }
    fn exec(&mut self, _args: &[&str]) {
        println!("Pong!");
    }
}

impl Command for CountCommand {
    fn get_name(&self) -> &str {
        "count"
    }
    fn exec(&mut self, args: &[&str]) {
        println!("found {} args", args.len());
    }
}

impl Command for TimesCommand {
    fn get_name(&self) -> &str {
        "times"
    }
    fn exec(&mut self, _args: &[&str]) {
        self.count += 1;
        println!("total timescommand calls: {}", self.count);   
    }
}

impl Command for EchoCommand {
    fn get_name(&self) -> &str {
        "echo"
    }
    fn exec(&mut self, args: &[&str]) {
        println!("{}", args.join(" "));
    }
}



fn main() {
    println!("sal");
}