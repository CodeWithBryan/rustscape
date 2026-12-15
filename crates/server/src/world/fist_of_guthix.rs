//! Fist of Guthix's reachable classes (`content/minigame/fog`): Reggie's
//! dialogue (ReggieDialogue, NPC 7601), the token reward shop on component
//! 732 (FOGRewardsInterface) and the two ladders' plugin interaction
//! (FogInteractionHandler with its ClimbPulse, scenery 30204 and 30203).
//! FOGActivityPlugin (the game itself, its lobby and waiting zones) is not
//! `@Initializable` and the original's scan never loads it.
//!
//! Corpus: `fixtures/fist-of-guthix` (`cargo xtask fist-of-guthix-oracle`).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

pub const REWARDS_CLASS: &str = "content.minigame.fog.FOGRewardsInterface";
pub const LADDERS_CLASS: &str = "content.minigame.fog.FogInteractionHandler";
pub const REGGIE_CLASS: &str = "content.minigame.fog.ReggieDialogue";
/// ClimbPulse's class (the MovementPulse FogInteractionHandler runs).
pub const CLIMB_PULSE_CLASS: &str = "content.minigame.fog.FogInteractionHandler$ClimbPulse";

pub const REGGIE: i32 = 7601;
pub const COMPONENT: i32 = 732;
pub const TOKENS: i32 = 12852;
pub const COINS: i32 = 995;
pub const LADDER_DOWN: i32 = 30204;
pub const LADDER_UP: i32 = 30203;
/// The ladders PluginInteraction(30204, 30203) registers, in its order.
pub const LADDERS: [i32; 2] = [LADDER_DOWN, LADDER_UP];

/// FOGRewardsInterface's buttons: (button, item, price).
pub const SHOP: [(i32, i32, i32); 35] = [
    (2, 12894, 300),
    (7, 12901, 200),
    (12, 12887, 100),
    (19, 12971, 150),
    (24, 12978, 100),
    (29, 12964, 50),
    (36, 12873, 1500),
    (41, 12880, 1000),
    (46, 12866, 250),
    (53, 12936, 150),
    (58, 12943, 200),
    (63, 12950, 300),
    (68, 12957, 500),
    (75, 12985, 15),
    (80, 12988, 30),
    (85, 12991, 50),
    (90, 12994, 75),
    (95, 12997, 100),
    (100, 13000, 150),
    (105, 13003, 200),
    (110, 13006, 300),
    (117, 12908, 50),
    (122, 12915, 100),
    (127, 12922, 200),
    (132, 12929, 300),
    (139, 12856, 75),
    (144, 12857, 100),
    (149, 12858, 200),
    (154, 12859, 200),
    (161, 12860, 200),
    (166, 12861, 200),
    (171, 12862, 200),
    (176, 12863, 75),
    (181, 12864, 75),
    (186, 12865, 75),
];

/// The interface option packets FOGRewardsInterface answers.
pub const VALUE: i32 = 155;
pub const BUY_1: i32 = 196;
pub const BUY_5: i32 = 124;
pub const BUY_10: i32 = 199;
pub const EXAMINE: i32 = 234;

/// The host the three classes run against: the player's inventory,
/// messages, dialogue interpreter, interfaces and pulse manager, the item
/// definitions and the world's settings, answered in the original's order.
pub trait Host {
    type P;
    /// `inventory.containsItem(Item(id, amount))`.
    fn contains(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.hasSpaceFor(Item(id, amount))`.
    fn has_space_for(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.remove(Item(id, amount))`.
    fn remove(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.add(Item(id, amount))`.
    fn add(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `ItemDefinition.forId(id).name`.
    fn item_name(&mut self, id: i32) -> Result<String>;
    /// `ItemDefinition.forId(id).examine`.
    fn item_examine(&mut self, id: i32) -> Result<String>;
    /// `log(FOGRewardsInterface::class.java, Log.WARN, text)`.
    fn warn(&mut self, text: &str) -> Result<()>;
    /// `GameWorld.settings?.allow_token_purchase == true`.
    fn allow_token_purchase(&mut self) -> Result<bool>;
    /// DialoguePlugin.options(options): "Select an Option".
    fn options(&mut self, p: &Self::P, options: &[&str]) -> Result<()>;
    /// `dialogueInterpreter.sendOptions(title, options)`.
    fn options_titled(&mut self, p: &Self::P, title: &str, options: &[&str]) -> Result<()>;
    /// DialoguePlugin.npc(lines): no NPC set, so as the plugin's first id.
    fn npc(&mut self, p: &Self::P, lines: &[&str]) -> Result<()>;
    /// DialoguePlugin.end().
    fn end(&mut self, p: &Self::P) -> Result<()>;
    /// `interfaceManager.open(Component(id))`.
    fn open_interface(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `ComponentDefinition.forId(732).plugin = FOGRewardsInterface()`.
    fn register_rewards(&mut self) -> Result<()>;
    /// `pulseManager.run(ClimbPulse(player, ladder))`: the MovementPulse to
    /// the ladder (DestinationFlag.OBJECT) whose arrival is
    /// [`climb_arrive`].
    fn run_climb_pulse(&mut self, p: &Self::P, ladder: i32) -> Result<()>;
    fn face_location(&mut self, p: &Self::P, at: [i32; 3]) -> Result<()>;
    /// `ClimbActionHandler.climbLadder(player, ladder, option)`.
    fn climb_ladder(&mut self, p: &Self::P, option: &str) -> Result<bool>;
}

/// The shop's row for a button.
pub fn shop_item(button: i32) -> Option<(i32, i32)> {
    SHOP.iter()
        .find(|(b, _, _)| *b == button)
        .map(|(_, item, price)| (*item, *price))
}

/// `FOGRewardsInterface.handle(player, component, opcode, button, slot,
/// itemId)`: true for every button.
pub fn rewards_handle<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    opcode: i32,
    button: i32,
) -> Result<bool> {
    let Some((item, price)) = shop_item(button) else {
        h.warn(&format!("Unhandled button ID for FOG interface: {button}"))?;
        return Ok(true);
    };
    match opcode {
        VALUE => {
            let name = h.item_name(item)?.replace("100", "");
            h.message(p, &format!("{name}: costs {price} tokens."))?;
        }
        BUY_1 => buy(h, p, item, price, 1)?,
        BUY_5 => buy(h, p, item, price, 5)?,
        BUY_10 => buy(h, p, item, price, 10)?,
        EXAMINE => {
            let examine = h.item_examine(item)?.replace("100", "");
            h.message(p, &examine)?;
        }
        _ => {}
    }
    Ok(true)
}

/// `handleBuyOption`: nothing at all without the tokens.
fn buy<H: Host + ?Sized>(h: &mut H, p: &H::P, item: i32, price: i32, amount: i32) -> Result<()> {
    let tokens = price.wrapping_mul(amount);
    if h.contains(p, TOKENS, tokens)? {
        if h.has_space_for(p, item, amount)? {
            h.remove(p, TOKENS, tokens)?;
            h.add(p, item, amount)?;
        } else {
            h.message(p, "You don't have enough space in your inventory.")?;
        }
    }
    Ok(())
}

/// A ReggieDialogue instance's stage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reggie {
    pub stage: i32,
}

/// `ReggieDialogue.newInstance(player)`: `FOGRewardsInterface().newInstance(Unit)`
/// (component 732's plugin registered again), then the new plugin.
pub fn reggie_new_instance<H: Host + ?Sized>(h: &mut H) -> Result<Reggie> {
    h.register_rewards()?;
    Ok(Reggie::default())
}

/// `ReggieDialogue.open()`.
pub fn reggie_open<H: Host + ?Sized>(h: &mut H, p: &H::P, d: &mut Reggie) -> Result<bool> {
    if h.allow_token_purchase()? {
        h.options(
            p,
            &[
                "Can I see your shop?",
                "Nevermind.",
                "Can I buy some tokens?",
            ],
        )?;
    } else {
        h.options(p, &["Can I see your shop?", "Nevermind."])?;
    }
    d.stage = 0;
    Ok(true)
}

/// `ReggieDialogue.handle(interfaceId, buttonId)`.
pub fn reggie_handle<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    d: &mut Reggie,
    button: i32,
) -> Result<bool> {
    match d.stage {
        0 => match button {
            1 => {
                h.npc(p, &["Certainly!"])?;
                d.stage += 1;
            }
            2 => h.end(p)?,
            3 => {
                h.npc(p, &["Sure thing. My tokens are 1000 coins", "each."])?;
                d.stage = 10;
            }
            _ => {}
        },
        1 => {
            h.end(p)?;
            h.open_interface(p, COMPONENT)?;
        }
        10 => {
            h.options_titled(p, "How many?", &["50", "100", "250", "500"])?;
            d.stage += 1;
        }
        11 => {
            let amount = match button {
                1 => 50,
                2 => 100,
                3 => 250,
                4 => 500,
                _ => 0,
            };
            if amount > 0 {
                if h.contains(p, COINS, 1000 * amount)? {
                    // The tokens are added before the coins are taken.
                    h.add(p, TOKENS, amount)?;
                    h.remove(p, COINS, 1000 * amount)?;
                } else {
                    h.message(p, "You dont have enough coins for that.")?;
                }
            }
            h.end(p)?;
        }
        _ => {}
    }
    Ok(true)
}

/// `FogInteractionHandler.handle(player, node)`: the ClimbPulse for either
/// ladder, false for any other id.
pub fn ladder_handle<H: Host + ?Sized>(h: &mut H, p: &H::P, id: i32) -> Result<bool> {
    if LADDERS.contains(&id) {
        h.run_climb_pulse(p, id)?;
        return Ok(true);
    }
    Ok(false)
}

/// ClimbPulse's `pulse()` on arrival: face the ladder, climb it.
pub fn climb_arrive<H: Host + ?Sized>(h: &mut H, p: &H::P, id: i32, at: [i32; 3]) -> Result<bool> {
    h.face_location(p, at)?;
    match id {
        LADDER_DOWN => {
            h.climb_ladder(p, "climb-down")?;
        }
        LADDER_UP => {
            h.climb_ladder(p, "climb-up")?;
        }
        _ => {}
    }
    Ok(true)
}
