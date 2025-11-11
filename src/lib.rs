use agent_stream_kit::ASKit;

pub mod screen;

pub fn register_agents(askit: &ASKit) {
    screen::register_agents(askit);
}
