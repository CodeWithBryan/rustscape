//! The familiars' conversations and their option plugins
//! (`content/global/skill/summoning/familiar`): `FamiliarDialoguePlugin`
//! (the pets' "interact"), `DismissDialoguePlugin` (the summoning tab's
//! "Dismiss" dialogue, key "dismiss_dial"), `LavaTitanDialogue` with
//! `LavaTitanOptionPlugin`, `SpiritKyattDialogue` with
//! `SpiritKyattOptionPlugin` (its scenery options too),
//! `SpiritGraahkDialogue` with `SpiritGraahkOptionPlugin` and
//! `SpiritGraahkDialogueFile`, and `BeaverDialogue`.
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
