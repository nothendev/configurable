# configurable

Unreasonably tiny GUI-oriented configuration framework.

This crate is based on a visitor pattern, where there are `Configurable`s which contain values, and the trait impl for `Configurable` just gives the visitor the values in order.

The visitor pattern makes all the code perfectly inlineable and, in turn, easily optimizeable and at last, stupidly fast.

## Usage

Please, for the love of god, use the derive macros.

Big example:

```rust
#[derive(Configurable, Deserialize, Serialize, Debug)]
struct AuraConfig {
    #[ranged(0.0..8.0)]
    #[default = 3.0]
    pub range: f32,
    #[tree]
    pub rotation_mode: RotationModeConfig
}

#[derive(NamedChoice, Debug, Clone, Copy, PartialEq, Eq)]
enum RotationMode {
    Grim,
    Custom
}

#[derive(ChoiceConfigurable, Deserialize, Serialize, Debug)]
#[choice(RotationMode)]
#[default = Grim]
struct RotationModeConfig {
    #[choice = Grim]
    grim: (),
    #[choice = Custom]
    custom: CustomRotationModeConfig
}

#[derive(Configurable, Deserialize, Serialize, Debug)]
struct CustomRotationModeConfig {
    #[ranged(0.1..180.0)]
    #[default = 90.0]
    yaw_speed: f32,
    #[ranged(0.1..90.0)]
    #[default = 45.0]
    pitch_speed: f32,
    #[default = true]
    on_tick: bool
}
```
