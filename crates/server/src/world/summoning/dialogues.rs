//! The familiars' conversations and their option plugins
//! (`content/global/skill/summoning/familiar`): `FamiliarDialoguePlugin`
//! (the pets' "interact"), `DismissDialoguePlugin` (the summoning tab's
//! "Dismiss" dialogue, key "dismiss_dial"), `LavaTitanDialogue` with
//! `LavaTitanOptionPlugin`, `SpiritKyattDialogue` with
//! `SpiritKyattOptionPlugin` (its scenery options too),
//! `SpiritGraahkDialogue` with `SpiritGraahkOptionPlugin` and
//! `SpiritGraahkDialogueFile`, `BeaverDialogue`, and
//! `content/global/skill/summoning/pet/KittenInteractDialogue` (the pets'
//! "interact-with", with its chase pulse).
//!
//! Each dialogue is its `open(args)` and `handle(interfaceId, buttonId)`
//! over a [`Host`] that answers for one dialogue plugin instance (its
//! player, `npc` field and `stage`); the interpreter, the familiar manager,
//! the teleporter and the scenery are the host's.
//! Corpus: `fixtures/summoning-dialogues` (docs/summoning-dialogues.md).
use crate::world::dialogue::FacialExpression;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A Java NullPointerException.
    Null,
    /// A ClassCastException.
    Cast,
    /// An ArrayIndexOutOfBoundsException.
    Index,
    /// A service the binding cannot answer.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// `FamiliarDialoguePlugin.getIds()`.
pub const FAMILIAR_DIALOGUE_IDS: [i32; 173] = [
    761, 762, 763, 764, 765, 766, 3505, 3598, 6969, 7259, 7260, 6964, 7249, 7251, 6960, 7241, 7243,
    6962, 7245, 7247, 6966, 7253, 7255, 6958, 7237, 7239, 6915, 7277, 7278, 7279, 7280, 7018, 7019,
    7020, 6908, 7313, 7316, 6947, 7293, 7295, 7297, 7299, 6911, 7261, 7263, 7265, 7267, 7269, 6919,
    7301, 7303, 7305, 7307, 6949, 6952, 6955, 6913, 7271, 7273, 6945, 7319, 7321, 7323, 7325, 7327,
    6922, 6942, 7210, 7212, 7214, 7216, 7218, 7220, 7222, 7224, 7226, 6900, 6902, 6904, 6906, 768,
    769, 770, 771, 772, 773, 3504, 8214, 6968, 7257, 7258, 6965, 7250, 7252, 6961, 7242, 7244,
    6963, 7246, 7248, 6967, 7254, 7256, 6859, 7238, 7240, 6916, 7281, 7282, 7283, 7284, 7015, 7016,
    7017, 6909, 7314, 7317, 11413, 6948, 7294, 7296, 7298, 7300, 6912, 7262, 7264, 7266, 7268,
    7270, 6920, 7302, 7304, 7306, 7308, 6950, 6953, 6956, 6914, 7272, 7274, 13090, 6946, 7320,
    7322, 7324, 7326, 7328, 6923, 6943, 7211, 7213, 7215, 7217, 7219, 7221, 7223, 7225, 7227, 6901,
    6903, 6905, 6907, 774, 775, 776, 777, 778, 779, 3503, 8216, 6951, 6954, 6957,
];
/// `DismissDialoguePlugin`'s dialogue name.
pub const DISMISS_DIALOGUE: &str = "dismiss_dial";
/// `LavaTitanDialogue.getIds()`.
pub const LAVA_TITAN_DIALOGUE: [i32; 1] = [8700];
/// The lava titan familiar `LavaTitanOptionPlugin` puts its handler on.
pub const LAVA_TITAN: i32 = 7341;
/// `SpiritKyattDialogue.getIds()`.
pub const KYATT_DIALOGUE: [i32; 2] = [7365, 7366];
/// `SpiritGraahkDialogue.getIds()` (`NPCs.SPIRIT_GRAAHK_7363`, `_7364`).
pub const GRAAHK_DIALOGUE: [i32; 2] = [7363, 7364];
/// `BeaverDialogue.getIds()`.
pub const BEAVER_DIALOGUE: [i32; 1] = [8635];

/// The class names, as the start-up scan lists them.
pub const FAMILIAR_DIALOGUE_CLASS: &str =
    "content.global.skill.summoning.familiar.FamiliarDialoguePlugin";
pub const DISMISS_CLASS: &str = "content.global.skill.summoning.familiar.DismissDialoguePlugin";
pub const LAVA_TITAN_CLASS: &str = "content.global.skill.summoning.familiar.LavaTitanDialogue";
pub const LAVA_TITAN_OPTION_CLASS: &str =
    "content.global.skill.summoning.familiar.LavaTitanOptionPlugin";
pub const KYATT_CLASS: &str = "content.global.skill.summoning.familiar.SpiritKyattDialogue";
pub const KYATT_OPTION_CLASS: &str =
    "content.global.skill.summoning.familiar.SpiritKyattOptionPlugin";
pub const GRAAHK_CLASS: &str = "content.global.skill.summoning.familiar.SpiritGraahkDialogue";
pub const GRAAHK_OPTION_CLASS: &str =
    "content.global.skill.summoning.familiar.SpiritGraahkOptionPlugin";
pub const BEAVER_CLASS: &str = "content.global.skill.summoning.familiar.BeaverDialogue";

/// `LavaTitanOptionPlugin.newInstance`'s registration.
pub const LAVA_TITAN_OPTIONS: [(i32, &str); 1] = [(LAVA_TITAN, "option:interact")];
/// `SpiritGraahkOptionPlugin.newInstance`'s registration.
pub const GRAAHK_OPTIONS: [(i32, &str); 1] = [(7363, "option:interact")];
/// `SpiritKyattOptionPlugin.newInstance`'s NPC registration.
pub const KYATT_NPC_OPTIONS: [(i32, &str); 1] = [(7365, "option:interact")];
/// `SpiritKyattOptionPlugin.newInstance`'s scenery registrations, in order
/// (28743 is put twice).
pub const KYATT_SCENERY_OPTIONS: [(i32, &str); 5] = [
    (28741, "option:open"),
    (28743, "option:climb-up"),
    (28743, "option:climb-up"),
    (14910, "option:take"),
    (14912, "option:take"),
];

/// `Skills.SUMMONING`.
pub const SUMMONING: i32 = 23;

/// Who `interpreter.sendDialogues(entity, expression, messages)` shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Speaker<N> {
    Player,
    Npc(N),
}

/// One dialogue plugin instance and the services its body calls.
pub trait Host {
    type Node: Clone;
    /// The plugin's `player`.
    fn player(&mut self) -> Result<Self::Node>;
    /// `stage`.
    fn stage(&mut self) -> i32;
    fn set_stage(&mut self, stage: i32);
    /// The plugin's `npc` field.
    fn npc(&mut self) -> Option<Self::Node>;
    fn set_npc(&mut self, npc: Option<Self::Node>);
    /// `node instanceof Familiar`.
    fn is_familiar(&mut self, node: &Self::Node) -> Result<bool>;
    /// `familiar.getOwner()`.
    fn owner(&mut self, familiar: &Self::Node) -> Result<Option<Self::Node>>;
    /// `a == b` (identity).
    fn same(&mut self, a: &Self::Node, b: &Self::Node) -> bool;
    /// `player.getPacketDispatch().sendMessage(text)`.
    fn packet_message(&mut self, text: &str) -> Result<()>;
    /// `player.sendMessage(text)`.
    fn send_message(&mut self, text: &str) -> Result<()>;
    /// `interpreter.sendDialogues(entity, expression, messages)`.
    fn send_dialogues(
        &mut self,
        speaker: Speaker<Self::Node>,
        expression: Option<FacialExpression>,
        lines: &[&str],
    ) -> Result<()>;
    /// `interpreter.sendOptions(title, options)`.
    fn send_options(&mut self, title: &str, options: &[&str]) -> Result<()>;
    /// `end()`.
    fn end(&mut self) -> Result<()>;
    /// `RandomFunction.random(a, b)`.
    fn random_range(&mut self, a: i32, b: i32) -> Result<i32>;
    /// `RandomFunction.random(max)`.
    fn random(&mut self, max: i32) -> Result<i32>;
    /// `player.getFamiliarManager().getFamiliar()`.
    fn familiar(&mut self) -> Result<Option<Self::Node>>;
    /// `familiar.startFollowing()`.
    fn start_following(&mut self, familiar: &Self::Node) -> Result<()>;
    /// `familiar instanceof Pet`.
    fn is_pet(&mut self, familiar: &Self::Node) -> Result<bool>;
    /// `((Pet) familiar).getItemId()`.
    fn pet_item_id(&mut self, pet: &Self::Node) -> Result<i32>;
    /// `player.getFamiliarManager().removeDetails(itemId)`.
    fn remove_details(&mut self, item_id: i32) -> Result<()>;
    /// `player.getFamiliarManager().dismiss()`.
    fn dismiss(&mut self) -> Result<()>;
    /// `WildernessZone.checkTeleport(player, level)`.
    fn check_teleport(&mut self, level: i32) -> Result<bool>;
    /// `player.getTeleporter().send(location, TeleportType.NORMAL)`.
    fn teleport_normal(&mut self, location: [i32; 3]) -> Result<()>;
    /// `player.getSkills().getStaticLevel(skill)`.
    fn static_level(&mut self, skill: i32) -> Result<i32>;
    /// `openDialogue(player, SpiritGraahkDialogueFile(), npc)`.
    fn open_graahk_file(&mut self, npc: Option<Self::Node>) -> Result<()>;
}

/// `npc = (NPC) args[0]`.
fn take_npc<H: Host>(h: &mut H, args: &[H::Node]) -> Result<H::Node> {
    let npc = args.first().cloned().ok_or(Error::Index)?;
    h.set_npc(Some(npc.clone()));
    Ok(npc)
}

/// The shared head of the familiar dialogues' `open`: `false` when the NPC
/// is no familiar, the message when it is someone else's (`Some(true)`),
/// `None` to go on.
fn owner_check<H: Host>(h: &mut H, args: &[H::Node], refusal: &str) -> Result<Option<bool>> {
    let npc = take_npc(h, args)?;
    if !h.is_familiar(&npc)? {
        return Ok(Some(false));
    }
    let owner = h.owner(&npc)?;
    let player = h.player()?;
    if !owner.is_some_and(|o| h.same(&o, &player)) {
        h.packet_message(refusal)?;
        return Ok(Some(true));
    }
    Ok(None)
}

fn npc_says<H: Host>(h: &mut H, lines: &[&str]) -> Result<()> {
    let npc = h.npc().ok_or(Error::Null)?;
    h.send_dialogues(Speaker::Npc(npc), None, lines)
}
fn player_says<H: Host>(h: &mut H, lines: &[&str]) -> Result<()> {
    h.send_dialogues(Speaker::Player, None, lines)
}

/// `FamiliarDialoguePlugin.open(args)`.
pub fn familiar_open<H: Host>(h: &mut H, args: &[H::Node]) -> Result<bool> {
    if let Some(answer) = owner_check(h, args, "This is not your follower.")? {
        return Ok(answer);
    }
    let stage = h.random_range(1, 3)?;
    h.set_stage(stage);
    match stage {
        1 => {
            npc_says(h, &["Are we going to be walking all day?"])?;
            h.set_stage(1);
        }
        2 => {
            npc_says(h, &["Yer lookin' tired. You should have a nap."])?;
            h.set_stage(20);
        }
        3 => {
            npc_says(h, &["I could do wi' a cup of tea, mind."])?;
            h.set_stage(30);
        }
        _ => {}
    }
    Ok(true)
}

/// `FamiliarDialoguePlugin.handle(interfaceId, buttonId)`.
pub fn familiar_handle<H: Host>(h: &mut H) -> Result<bool> {
    let (next, step): (i32, fn(&mut H) -> Result<()>) = match h.stage() {
        1 => (10, |h| {
            player_says(h, &["Well, I could carry you if you like."])
        }),
        10 => (11, |h| npc_says(h, &["That would be great!"])),
        11 => (12, |h| {
            player_says(
                h,
                &[
                    "You know, you won't grow up to be big and strong",
                    "if you keep getting carried everywhere.",
                ],
            )
        }),
        12 => (99, |h| npc_says(h, &["I know, I know."])),
        2 => (20, |h| {
            npc_says(h, &["Yer lookin' tired. You should have a nap."])
        }),
        20 => (21, |h| {
            player_says(h, &["Is it me who needs a rest or you?"])
        }),
        21 => (22, |h| {
            npc_says(h, &["Well, if you took one, I might too..."])
        }),
        22 => (23, |h| player_says(h, &["Yeah, I thought as much."])),
        23 => (99, |h| npc_says(h, &["Grumble..."])),
        3 => (30, |h| npc_says(h, &["I could do wi' a cup of tea, mind."])),
        30 => (31, |h| {
            player_says(h, &["I don't know if a cup of tea would be good for you."])
        }),
        31 => (99, |h| npc_says(h, &["Fair 'nuff, then."])),
        99 => {
            h.end()?;
            let familiar = h.familiar()?.ok_or(Error::Null)?;
            h.start_following(&familiar)?;
            return Ok(true);
        }
        _ => return Ok(true),
    };
    step(h)?;
    h.set_stage(next);
    Ok(true)
}

/// `DismissDialoguePlugin.open(args)`.
pub fn dismiss_open<H: Host>(h: &mut H) -> Result<bool> {
    let familiar = h.familiar()?;
    let pet = match &familiar {
        Some(f) => h.is_pet(f)?,
        None => false,
    };
    if pet {
        h.send_options("Free pet", &["Yes", "No"])?;
    } else {
        h.send_options("Dismiss Familiar", &["Yes", "No"])?;
    }
    Ok(true)
}

/// `DismissDialoguePlugin.handle(interfaceId, buttonId)`.
pub fn dismiss_handle<H: Host>(h: &mut H, button: i32) -> Result<bool> {
    match h.stage() {
        0 => match button {
            1 => {
                let familiar = h.familiar()?;
                let pet = match &familiar {
                    Some(f) => h.is_pet(f)?,
                    None => false,
                };
                if pet {
                    player_says(h, &["Run along; I'm setting you free."])?;
                    let pet = h.familiar()?.ok_or(Error::Null)?;
                    let item = h.pet_item_id(&pet)?;
                    h.remove_details(item)?;
                } else {
                    h.end()?;
                }
                h.dismiss()?;
                h.set_stage(1);
            }
            2 => h.end()?,
            _ => {}
        },
        1 => h.end()?,
        _ => {}
    }
    Ok(true)
}

/// A familiar's "Chat"/"Teleport" dialogue (lava titan, kyatt, graahk).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Teleporter {
    LavaTitan,
    Kyatt,
    Graahk,
}
impl Teleporter {
    fn refusal(self) -> &'static str {
        match self {
            Self::Kyatt => "This is not your follower.",
            _ => "This is not your familiar.",
        }
    }
    fn options(self) -> [&'static str; 2] {
        match self {
            Self::LavaTitan => ["Chat", "Teleport to Lava Maze"],
            _ => ["Chat", "Teleport"],
        }
    }
    fn no_chat(self) -> &'static str {
        match self {
            Self::LavaTitan => "The lava titan does not feel like talking now.",
            Self::Kyatt => "The Kyatt does not feel like talking now.",
            Self::Graahk => "The Graahk does not feel like talking now.",
        }
    }
    fn too_deep(self) -> &'static str {
        match self {
            Self::LavaTitan => "You cannot teleport with the Lava Titan above level 20 wilderness.",
            Self::Kyatt => "You cannot teleport with the Kyatt above level 20 wilderness.",
            Self::Graahk => "You cannot teleport with the Graahk above level 20 wilderness.",
        }
    }
    /// The teleport's `Location(x, y)`.
    pub fn destination(self) -> [i32; 3] {
        match self {
            Self::LavaTitan => [3048, 3820, 0],
            Self::Kyatt => [2326, 3636, 0],
            Self::Graahk => [2786, 3002, 0],
        }
    }
}

/// `LavaTitanDialogue`, `SpiritKyattDialogue`, `SpiritGraahkDialogue`:
/// `open(args)`.
pub fn teleporter_open<H: Host>(h: &mut H, which: Teleporter, args: &[H::Node]) -> Result<bool> {
    if let Some(answer) = owner_check(h, args, which.refusal())? {
        return Ok(answer);
    }
    h.send_options("Select an Option", &which.options())?;
    Ok(true)
}

/// Their `handle(interfaceId, buttonId)` (the button alone decides).
pub fn teleporter_handle<H: Host>(h: &mut H, which: Teleporter, button: i32) -> Result<bool> {
    match button {
        1 => {
            if which == Teleporter::Graahk && h.static_level(SUMMONING)? >= 67 {
                let npc = h.npc();
                h.open_graahk_file(npc)?;
            } else {
                h.send_message(which.no_chat())?;
                h.end()?;
            }
        }
        2 => {
            if !h.check_teleport(20)? {
                h.send_message(which.too_deep())?;
                h.end()?;
            } else {
                h.teleport_normal(which.destination())?;
                h.end()?;
            }
        }
        _ => {}
    }
    Ok(true)
}

/// `BeaverDialogue.open(args)`.
pub fn beaver_open<H: Host>(h: &mut H, args: &[H::Node]) -> Result<bool> {
    take_npc(h, args)?;
    h.send_dialogues(
        Speaker::Player,
        Some(FacialExpression::HalfGuilty),
        &[
            "How much wood would a woodchuck chuck if a",
            "woodchuck could chuck wood?",
        ],
    )?;
    h.set_stage(0);
    Ok(true)
}

/// `BeaverDialogue.handle(interfaceId, buttonId)`.
pub fn beaver_handle<H: Host>(h: &mut H) -> Result<bool> {
    match h.stage() {
        0 => {
            // sendDialogues(npc, ...): a null npc is an NPC-less entity.
            let npc = h.npc().ok_or(Error::Null)?;
            h.send_dialogues(
                Speaker::Npc(npc),
                Some(FacialExpression::HalfGuilty),
                &[
                    "Approximately 32,768 depending on his woodcutting",
                    "level.",
                ],
            )?;
            h.set_stage(1);
        }
        1 => h.end()?,
        _ => {}
    }
    Ok(true)
}

/// The option plugins' calls.
pub trait OptionHost {
    type Node: Clone;
    /// `player.getDialogueInterpreter().open(id, npc)`.
    fn open_dialogue(&mut self, id: i32, npc: &Self::Node) -> Result<bool>;
    /// `node.asNpc()`: the node as an NPC (a ClassCastException otherwise).
    fn as_npc(&mut self, node: &Self::Node) -> Result<Self::Node>;
    /// `node.getId()`.
    fn id(&mut self, node: &Self::Node) -> Result<i32>;
    /// `player.animate(new Animation(id))`.
    fn animate(&mut self, id: i32) -> Result<()>;
    /// `player.teleport(location)`.
    fn teleport(&mut self, location: [i32; 3]) -> Result<()>;
    /// `player.getInventory().add(new Item(id, 1))`.
    fn inventory_add(&mut self, id: i32) -> Result<bool>;
    /// `player.getPacketDispatch().sendMessage(text)`.
    fn packet_message(&mut self, text: &str) -> Result<()>;
    /// `SceneryBuilder.replace(scenery, scenery.transform(id), ticks)`.
    fn replace_scenery(&mut self, scenery: &Self::Node, id: i32, ticks: i32) -> Result<()>;
}

/// `LavaTitanOptionPlugin.handle`: the lava titan's own dialogue (8700).
pub fn lava_titan_option<H: OptionHost>(h: &mut H, node: &H::Node) -> Result<bool> {
    let npc = h.as_npc(node)?;
    h.open_dialogue(LAVA_TITAN_DIALOGUE[0], &npc)?;
    Ok(true)
}

/// `SpiritGraahkOptionPlugin.handle`: `open(SPIRIT_GRAAHK_7364, npc)`.
pub fn graahk_option<H: OptionHost>(h: &mut H, node: &H::Node) -> Result<bool> {
    let npc = h.as_npc(node)?;
    h.open_dialogue(GRAAHK_DIALOGUE[1], &npc)?;
    Ok(true)
}

/// `Items.BRONZE_AXE_1351`, `BRONZE_PICKAXE_1265`.
pub const BRONZE_AXE: i32 = 1351;
pub const BRONZE_PICKAXE: i32 = 1265;

/// `SpiritKyattOptionPlugin.handle(player, node, option)`.
pub fn kyatt_option<H: OptionHost>(h: &mut H, node: &H::Node) -> Result<bool> {
    match h.id(node)? {
        7365 => {
            let npc = h.as_npc(node)?;
            h.open_dialogue(7365, &npc)?;
        }
        28741 => {
            h.animate(827)?;
            h.teleport([2333, 10015, 0])?;
        }
        28743 => {
            h.animate(828)?;
            h.teleport([2328, 3646, 0])?;
        }
        id @ (14912 | 14910) => {
            let item = if id == 14912 {
                BRONZE_AXE
            } else {
                BRONZE_PICKAXE
            };
            if !h.inventory_add(item)? {
                h.packet_message("You don't have enough inventory space.")?;
                return Ok(true);
            }
            h.replace_scenery(node, 14908, 500)?;
        }
        _ => {}
    }
    Ok(true)
}

/// One declaration of `SpiritGraahkDialogueFile.addConversation()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// `exec { loadLabel(player, LABELS[random(4)]) }`.
    Exec,
    Label(&'static str),
    Player(FacialExpression, &'static [&'static str]),
    Npc(FacialExpression, &'static [&'static str]),
}

/// The labels `exec` picks from, by `RandomFunction.random(4)`.
pub const GRAAHK_LABELS: [&str; 4] = [
    "spiky spikes",
    "pet the spikes",
    "therapeutic spikes",
    "inspect the spikes",
];

/// `SpiritGraahkDialogueFile.addConversation()`, in declaration order.
pub const GRAAHK_FILE: &[Step] = {
    use FacialExpression::{
        Angry, GhraakShakeMild as Mild, GhraakShakeVigorous as Vigorous, GraahkNod as Nod,
        HalfAsking, Happy, Neutral, Suspicious,
    };
    use Step::{Exec, Label, Npc, Player};
    &[
        Exec,
        Label("spiky spikes"),
        Player(
            Neutral,
            &["Your spikes are looking particularly spiky today."],
        ),
        Npc(Vigorous, &["Graaaaahk raaaawr?", "(Really, you think so?)"]),
        Player(Happy, &["Yes. Most pointy, indeed."]),
        Npc(
            Vigorous,
            &[
                "Raaaawr...",
                "(That's really kind of you to say. I was going to spike",
                "you but I won't now...)",
            ],
        ),
        Player(Happy, &["Thanks?"]),
        Npc(
            Vigorous,
            &["...Grrrrr ark.", "(...I'll do it later instead.)"],
        ),
        Player(Happy, &["*Sigh!*"]),
        Label("pet the spikes"),
        Npc(
            Mild,
            &[
                "Graahk grrrrowl?",
                "(My spikes hurt, could you pet them for me?)",
            ],
        ),
        Player(
            Happy,
            &[
                "Aww, of course I can I'll just... Oww! I think you drew",
                "blood that time.",
            ],
        ),
        Label("therapeutic spikes"),
        Npc(Mild, &["Graahk!", "(Hi!)"]),
        Player(Suspicious, &["Hello. Are you going to spike me again?"]),
        Npc(
            Vigorous,
            &[
                "Grar rawr howl!",
                "(No, I got a present to apologise for last time.)",
            ],
        ),
        Player(Happy, &["That's really sweet, thank you."]),
        Npc(
            Nod,
            &[
                "Howl graaahk rawr.",
                "(Here you go, it's a special cushion to make you",
                "comfortable.)",
            ],
        ),
        Player(Angry, &["It's made of spikes!"]),
        Npc(
            Vigorous,
            &[
                "Howl graaahk rawr.",
                "(Yes, but they're therapeutic spikes.)",
            ],
        ),
        Player(Angry, &["..."]),
        Label("inspect the spikes"),
        Player(Happy, &["How's your day going?"]),
        Npc(
            Vigorous,
            &[
                "Graaahk. Grak grak!",
                "(It's great! Actually I've got something to show you!)",
            ],
        ),
        Player(HalfAsking, &["Oh? What's that?"]),
        Npc(
            Nod,
            &["Grrrrrk hiss graaaaa!", "(You'll need to get closer!)"],
        ),
        Player(HalfAsking, &["I can't see anything..."]),
        Npc(
            Vigorous,
            &[
                "Grah grr aaaaahk grahk.",
                "(It's really small - even closer.)",
            ],
        ),
        Player(Angry, &["Oww! I'm going to have your spikes trimmed!"]),
    ]
};

/// The label `exec` loads for a `random(4)` draw (none outside 0..=3).
pub fn graahk_label(draw: i32) -> Option<&'static str> {
    usize::try_from(draw)
        .ok()
        .and_then(|i| GRAAHK_LABELS.get(i).copied())
}

/// `DialogueInterpreter.getDialogueKey(name)`: `1 << 16 | name.hashCode()`.
pub fn dialogue_key(name: &str) -> i32 {
    let hash = name
        .encode_utf16()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)));
    (1 << 16) | hash
}

/// `KittenInteractDialogue.getIds()`: the pets' "interact-with".
pub const KITTEN_DIALOGUE: [i32; 1] = [343823];
pub const KITTEN_CLASS: &str = "content.global.skill.summoning.pet.KittenInteractDialogue";
/// `PLAYER_STROKE_ANIMATION`, `KITTEN_STROKE_ANIMATION`.
pub const PLAYER_STROKE: i32 = 9224;
pub const KITTEN_STROKE: i32 = 9173;
/// `new Pulse(5)`: the chase's delay.
pub const VERMIN_DELAY: i32 = 5;

/// The calls `KittenInteractDialogue` makes beyond the other dialogues'.
pub trait KittenHost: Host {
    /// `entity.face(target)`.
    fn face(&mut self, entity: &Self::Node, target: &Self::Node) -> Result<()>;
    /// `entity.animate(new Animation(id))`.
    fn animate(&mut self, entity: &Self::Node, id: i32) -> Result<()>;
    /// `entity.sendChat(text)`.
    fn send_chat(&mut self, entity: &Self::Node, text: &str) -> Result<()>;
    /// `entity.getLocation()`.
    fn location(&mut self, entity: &Self::Node) -> Result<[i32; 3]>;
    /// `RegionManager.getLocalNPCs(location, distance)`, in its order.
    fn local_npcs(&mut self, location: [i32; 3], distance: i32) -> Result<Vec<Self::Node>>;
    /// `npc.getName()`.
    fn name(&mut self, npc: &Self::Node) -> Result<String>;
    /// `Pathfinder.find(mover, destination).walk(mover)`.
    fn walk_to(&mut self, mover: &Self::Node, destination: &Self::Node) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(5) {...})`: the pulse's body
    /// is [`kitten_vermin_pulse`].
    fn submit_vermin_pulse(&mut self) -> Result<()>;
    /// `familiar.dismiss()` (the familiar's own, not the manager's).
    fn dismiss_familiar(&mut self, familiar: &Self::Node) -> Result<()>;
    /// `familiar.call()`.
    fn call(&mut self, familiar: &Self::Node) -> Result<bool>;
}

/// `Location.getDistance(first, second)`: x and y only.
pub fn distance(first: [i32; 3], second: [i32; 3]) -> f64 {
    let dx = first[0].wrapping_sub(second[0]);
    let dy = first[1].wrapping_sub(second[1]);
    f64::from(dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy))).sqrt()
}

/// `player.getFamiliarManager().getFamiliar()` dereferenced.
fn the_familiar<H: Host>(h: &mut H) -> Result<H::Node> {
    h.familiar()?.ok_or(Error::Null)
}

/// `KittenInteractDialogue.open(args)`.
pub fn kitten_open<H: KittenHost>(h: &mut H) -> Result<bool> {
    h.send_options(
        "Interact with Kitten",
        &["Stroke", "Chase vermin", "Shoo away"],
    )?;
    h.set_stage(0);
    Ok(true)
}

/// `KittenInteractDialogue.handle(interfaceId, buttonId)`.
pub fn kitten_handle<H: KittenHost>(h: &mut H, button: i32) -> Result<bool> {
    match h.stage() {
        0 => match button {
            1 => {
                let player = h.player()?;
                let familiar = the_familiar(h)?;
                h.face(&familiar, &player)?;
                h.animate(&player, PLAYER_STROKE)?;
                let familiar = the_familiar(h)?;
                h.animate(&familiar, KITTEN_STROKE)?;
                let familiar = the_familiar(h)?;
                h.send_chat(&familiar, "Purr...purr...")?;
                player_says(h, &["That cat sure loves to be stroked."])?;
                h.set_stage(99);
            }
            2 => chase_vermin(h)?,
            3 => {
                h.send_options("Are you sure?", &["Yes I am.", "No I'm not."])?;
                h.set_stage(560);
            }
            _ => {}
        },
        560 => match button {
            1 => {
                if h.familiar()?.is_some() {
                    let player = h.player()?;
                    h.send_chat(&player, "Shoo cat!")?;
                    // (Pet) player.getFamiliarManager().getFamiliar().
                    let pet = the_familiar(h)?;
                    if !h.is_pet(&pet)? {
                        return Err(Error::Cast);
                    }
                    // currentPet.getItemId() is a field of the object the
                    // cast kept: read before the dismiss, which unbinds it.
                    let item = h.pet_item_id(&pet)?;
                    let familiar = the_familiar(h)?;
                    h.send_chat(&familiar, "Miaow!")?;
                    let familiar = the_familiar(h)?;
                    h.dismiss_familiar(&familiar)?;
                    h.remove_details(item)?;
                    h.packet_message("The cat has run away.")?;
                }
                h.end()?;
            }
            2 => h.end()?,
            _ => {}
        },
        99 => {
            if let Some(familiar) = h.familiar()? {
                h.send_chat(&familiar, "Miaow!")?;
            }
            h.end()?;
        }
        _ => {}
    }
    Ok(true)
}

/// "Chase vermin": the local NPC scan, then the chase or the refusal.
fn chase_vermin<H: KittenHost>(h: &mut H) -> Result<()> {
    h.end()?;
    let player = h.player()?;
    h.send_chat(&player, "Go on puss...kill that rat!")?;
    let mut cant = true;
    let mut rat = None;
    let at = h.location(&player)?;
    for n in h.local_npcs(at, 10)? {
        // A name without "rat" clears the flag and the scan goes on.
        if !h.name(&n)?.contains("rat") {
            cant = false;
            continue;
        }
        let familiar = the_familiar(h)?;
        let from = h.location(&familiar)?;
        if distance(h.location(&n)?, from) < 8.0 {
            cant = true;
            rat = Some(n);
            break;
        }
        cant = false;
    }
    if !cant {
        return h.packet_message("Your cat cannot get to its prey.");
    }
    let familiar = the_familiar(h)?;
    h.send_chat(&familiar, "Meeeoooooowwww!")?;
    let familiar = the_familiar(h)?;
    // No NPC in the scan leaves `rat` null: `Pathfinder.find` throws on its
    // location before any search.
    let rat = rat.ok_or(Error::Null)?;
    h.walk_to(&familiar, &rat)?;
    h.send_chat(&rat, "Eeek!")?;
    h.submit_vermin_pulse()
}

/// The chase's `Pulse(5).pulse()`: the familiar is called back and the rat
/// gets away; true (the pulse stops).
pub fn kitten_vermin_pulse<H: KittenHost>(h: &mut H) -> Result<bool> {
    let familiar = the_familiar(h)?;
    h.call(&familiar)?;
    h.packet_message("The rat manages to get away!")?;
    Ok(true)
}

/// `MacawNPC.getIds()`: `MacawDialogue`'s ids (`MacawNPC.this.getIds()`).
pub const MACAW_DIALOGUE: [i32; 2] = [6851, 6852];
pub const MACAW_NPC_CLASS: &str = "content.global.skill.summoning.familiar.MacawNPC";
pub const MACAW_CLASS: &str = "content.global.skill.summoning.familiar.MacawNPC$MacawDialogue";
pub const REMOTE_VIEW_CLASS: &str = "content.global.skill.summoning.familiar.RemoteViewDialogue";
/// `RemoteViewer.DIALOGUE_NAME`.
pub const REMOTE_VIEW_DIALOGUE: &str = "remote-view";
/// `RemoteViewer.HEIGHT`.
pub const VIEW_HEIGHT: i32 = 1000;
/// `MacawNPC.getViewAnimation()`: `Animation.create(8013)`.
pub const MACAW_VIEW_ANIMATION: i32 = 8013;
/// `new Pulse(5)` before the view, `new Pulse(13)` before the reset.
pub const VIEW_DELAY: i32 = 5;
pub const RESET_DELAY: i32 = 13;

/// `RemoteViewer.ViewType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewType {
    North,
    East,
    South,
    West,
    StraightUp,
}
impl ViewType {
    /// `ViewType.values()`.
    pub const VALUES: [ViewType; 5] = [
        ViewType::North,
        ViewType::East,
        ViewType::South,
        ViewType::West,
        ViewType::StraightUp,
    ];
    /// `name().toLowerCase()`.
    pub fn lower_name(self) -> &'static str {
        match self {
            ViewType::North => "north",
            ViewType::East => "east",
            ViewType::South => "south",
            ViewType::West => "west",
            ViewType::StraightUp => "straight_up",
        }
    }
    /// The step of the type's `Direction`: EAST is built with
    /// `Direction.WEST` and WEST with `Direction.EAST`, as the original
    /// declares them; STRAIGHT_UP has none.
    pub fn step(self) -> Option<(i32, i32)> {
        match self {
            ViewType::North => Some((0, 1)),
            ViewType::East => Some((-1, 0)),
            ViewType::South => Some((0, -1)),
            ViewType::West => Some((1, 0)),
            ViewType::StraightUp => None,
        }
    }
    /// `getLocationTransform(player)`: ten steps of the direction from the
    /// player's location, or the location itself.
    pub fn location_transform(self, [x, y, z]: [i32; 3]) -> [i32; 3] {
        match self.step() {
            Some((dx, dy)) => [x + dx * 10, y + dy * 10, z],
            None => [x, y, z],
        }
    }
}

/// `CameraContext.CameraType` of the three packets the viewer sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Camera {
    Position,
    Rotation,
    Reset,
}

/// One `RemoteViewer`: its player, familiar, animation and type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Viewer<N> {
    pub player: N,
    pub familiar: N,
    pub animation: Option<i32>,
    pub kind: ViewType,
}

/// Which of the viewer's pulses a submitted pulse runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewPulse<N> {
    /// `startViewing`'s `Pulse(5)`: `view()`.
    View(Viewer<N>),
    /// `view`'s `Pulse(13)`: `reset()`.
    Reset(Viewer<N>),
}

/// The calls `MacawDialogue`, `RemoteViewDialogue` and `RemoteViewer` make
/// beyond the kitten's.
pub trait ViewHost: KittenHost {
    /// The dialogue's own `familiar` field (not `npc`).
    fn held(&mut self) -> Option<Self::Node>;
    fn set_held(&mut self, familiar: Option<Self::Node>);
    /// `interpreter.sendDialogues(npcId, expression, messages)`.
    fn send_npc_id_dialogue(
        &mut self,
        npc_id: i32,
        expression: FacialExpression,
        lines: &[&str],
    ) -> Result<()>;
    /// `player.getDialogueInterpreter().open(name, familiar)`.
    fn open_named(&mut self, name: &str, familiar: &Self::Node) -> Result<()>;
    /// `familiar instanceof BurdenBeast`.
    fn is_burden_beast(&mut self, familiar: &Self::Node) -> Result<bool>;
    /// `BurdenBeast.openInterface()`.
    fn open_interface(&mut self, familiar: &Self::Node) -> Result<()>;
    /// `Familiar.getViewAnimation()` (`None`: null).
    fn view_animation(&mut self, familiar: &Self::Node) -> Result<Option<i32>>;
    /// `entity.lock()` and `entity.unlock()`.
    fn lock(&mut self, entity: &Self::Node) -> Result<()>;
    fn unlock(&mut self, entity: &Self::Node) -> Result<()>;
    /// `familiar.isActive()`.
    fn is_active(&mut self, familiar: &Self::Node) -> Result<bool>;
    /// `PacketRepository.send(CameraViewPacket.class, new CameraContext(player,
    /// type, x, y, height, speed, zoomSpeed))`.
    #[allow(clippy::too_many_arguments)]
    fn camera(
        &mut self,
        player: &Self::Node,
        kind: Camera,
        x: i32,
        y: i32,
        height: i32,
        speed: i32,
        zoom_speed: i32,
    ) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(delay) {...})`: the pulse's
    /// body is [`view_pulse`].
    fn submit_view_pulse(&mut self, delay: i32, pulse: ViewPulse<Self::Node>) -> Result<()>;
}

/// `familiar = (Familiar) args[0]`.
fn take_familiar<H: ViewHost>(h: &mut H, args: &[H::Node]) -> Result<H::Node> {
    let familiar = args.first().cloned().ok_or(Error::Index)?;
    if !h.is_familiar(&familiar)? {
        return Err(Error::Cast);
    }
    h.set_held(Some(familiar.clone()));
    Ok(familiar)
}

/// `MacawDialogue.open(args)`.
pub fn macaw_open<H: ViewHost>(h: &mut H, args: &[H::Node]) -> Result<bool> {
    take_familiar(h, args)?;
    h.send_options("Select an Option", &["Chat", "Remote view", "Withdraw"])?;
    Ok(true)
}

/// `MacawDialogue.handle(interfaceId, buttonId)`.
pub fn macaw_handle<H: ViewHost>(h: &mut H, button: i32) -> Result<bool> {
    match h.stage() {
        0 => match button {
            1 => {
                // npc(...) with a null `npc` field: getIds()[0], 6851
                // (FRIENDLY, under 8591).
                h.send_npc_id_dialogue(
                    MACAW_DIALOGUE[0],
                    FacialExpression::Friendly,
                    &["Awh! Gimme the rum! Gimme the rum!"],
                )?;
                h.set_stage(1);
            }
            2 => {
                h.end()?;
                // RemoteViewer.openDialogue(player, familiar).
                let familiar = h.held().ok_or(Error::Null)?;
                h.open_named(REMOTE_VIEW_DIALOGUE, &familiar)?;
            }
            3 => {
                h.end()?;
                let familiar = h.held().ok_or(Error::Null)?;
                if !h.is_burden_beast(&familiar)? {
                    return Err(Error::Cast);
                }
                h.open_interface(&familiar)?;
            }
            _ => {}
        },
        1 => {
            player_says(
                h,
                &[
                    " I don't think you'll like the stuff. Besides, I think there",
                    "is a law about feeding birds alcohol.",
                ],
            )?;
            h.set_stage(2);
        }
        2 => h.end()?,
        _ => {}
    }
    Ok(true)
}

/// `RemoteViewDialogue.open(args)`.
pub fn remote_view_open<H: ViewHost>(h: &mut H, args: &[H::Node]) -> Result<bool> {
    take_familiar(h, args)?;
    h.send_options(
        "Select an Option",
        &["North", "East", "South", "West", "Straight up"],
    )?;
    Ok(true)
}

/// `RemoteViewDialogue.handle(interfaceId, buttonId)`: `end()`, then
/// `RemoteViewer.create(player, familiar, familiar.getViewAnimation(),
/// ViewType.values()[-1 + buttonId]).startViewing()`.
pub fn remote_view_handle<H: ViewHost>(h: &mut H, button: i32) -> Result<bool> {
    h.end()?;
    let player = h.player()?;
    let familiar = h.held().ok_or(Error::Null)?;
    let animation = h.view_animation(&familiar)?;
    let kind = usize::try_from(button - 1)
        .ok()
        .and_then(|i| ViewType::VALUES.get(i).copied())
        .ok_or(Error::Index)?;
    start_viewing(
        h,
        Viewer {
            player,
            familiar,
            animation,
            kind,
        },
    )?;
    Ok(true)
}

/// `RemoteViewer.startViewing()`.
pub fn start_viewing<H: ViewHost>(h: &mut H, viewer: Viewer<H::Node>) -> Result<()> {
    h.lock(&viewer.player)?;
    // familiar.animate(animation): a null animation is the binding's to
    // refuse (no ported familiar but the macaw reaches this).
    let animation = viewer.animation.ok_or_else(|| {
        Error::Binding("RemoteViewer with a null view animation (Entity.animate(null))".into())
    })?;
    h.animate(&viewer.familiar, animation)?;
    let name = h.name(&viewer.familiar)?.to_lowercase();
    let whither = if viewer.kind == ViewType::StraightUp {
        "directly up".to_owned()
    } else {
        format!("to the {}", viewer.kind.lower_name())
    };
    h.packet_message(&format!("You send the {name} to fly {whither}..."))?;
    h.submit_view_pulse(VIEW_DELAY, ViewPulse::View(viewer))
}

/// A viewer pulse's body: `view()` or `reset()`; true (the pulse stops).
pub fn view_pulse<H: ViewHost>(h: &mut H, pulse: ViewPulse<H::Node>) -> Result<bool> {
    match pulse {
        ViewPulse::View(viewer) => {
            // canView(): the familiar is active.
            if !h.is_active(&viewer.familiar)? {
                return Ok(true);
            }
            // sendCamera(0, 0, 0, 0): every type's offsets are zero.
            let at = h.location(&viewer.player)?;
            let [x, y, _] = viewer.kind.location_transform(at);
            h.camera(&viewer.player, Camera::Position, x, y, VIEW_HEIGHT, 1, 100)?;
            h.camera(&viewer.player, Camera::Rotation, x, y, VIEW_HEIGHT, 1, 90)?;
            h.submit_view_pulse(RESET_DELAY, ViewPulse::Reset(viewer))?;
        }
        ViewPulse::Reset(viewer) => {
            h.call(&viewer.familiar)?;
            h.unlock(&viewer.player)?;
            h.camera(&viewer.player, Camera::Reset, 0, 0, VIEW_HEIGHT, 1, 100)?;
        }
    }
    Ok(true)
}
