use configurable::*;
use configurable::support::{Data, Range};

#[derive(
    NamedChoice, Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
enum AuraRequires {
    Weapon,
    Click,
}

#[derive(Configurable, Debug)]
struct AuraConfig {
    #[range(0.0f32..8.0f32)]
    #[default = 3.0]
    pub range: f32,
    #[tree]
    #[default(MultiEnum::default(&[AuraRequires::Click]))]
    pub requires: MultiEnum<AuraRequires>,
}

struct DebugVisitor;

impl Visitor for DebugVisitor {
    fn visit_multi_enum<'a, E: NamedChoice>(
        &mut self,
        name: &'static str,
        default: &'static [E],
        value: &mut std::collections::HashSet<E>,
    ) {
        println!("multi enum {} (default: {:?}): {:?}", name, default.iter().map(|it| it.name()).collect::<Vec<_>>(), value.iter().map(|it| it.name()).collect::<Vec<_>>());
    }

    fn visit_f32(&mut self, name: &'static str, default: f32, range: Range<f32>, value: &mut f32) {
        println!(
            "f32 {} (default: {:?}, range: {:?}): {:?}",
            name, default, range, value
        );
    }
}

fn main() {
    let mut config = AuraConfig {
        range: 5.0,
        requires: MultiEnum::new([AuraRequires::Weapon, AuraRequires::Click]),
    };

    let data = <AuraConfig as Value>::Data::construct("Aura", (), ());

    config.accept_values(&data, &mut DebugVisitor);
}
