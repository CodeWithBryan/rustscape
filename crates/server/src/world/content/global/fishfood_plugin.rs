//! `FishfoodPlugin` (content/global/handlers/item/withitem/FishfoodPlugin.java):
//! the item-on-item uses of `FishFoodUses` (poison on fish food for Ernest
//! the Chicken's piranhas, and the guam, seaweed and fishbowl uses), each
//! run as a one-tick pulse on the player's pulse manager that removes both
//! items, animates, says what was made, adds the product and locks the
//! player for two ticks.
//!
//! Checked against fixtures/manor-fountain-dialogue
//! (oracle/manor-fountain-dialogue), which compiles it with the Draynor
//! Manor plugins under Ernest the Chicken's overlay; docs/ernest-the-chicken.md
//! has the scope. `player.lock` is Rune Mysteries' service, the removal
//! Mathias's (`remove(Item...)`: each without the listener, then `update()`).
use crate::world::{
    content::{
        self, Actor, Anim, Container, lumbridge::rune_mysteries::Host as Rm,
        pisc::mathias_flaconry_dialogue::Host as Remove,
    },
    dialogue::{self as d, Error, NodeHandle, Result, text},
    dialogue_dsl as dsl,
};

/// FishfoodPlugin's class name and simple name.
pub const CLASS: &str = "content.global.handlers.item.withitem.FishfoodPlugin";
pub const SIMPLE_NAME: &str = "FishfoodPlugin";
/// `FISH_FOOD`, `POISON`, `POISONED_FISH_FOOD`.
pub const FISH_FOOD: i32 = 272;
pub const POISON: i32 = 273;
pub const POISONED_FISH_FOOD: i32 = 274;
/// The pulse's animation.
pub const ANIMATION: i32 = 1309;

/// `FishFoodUses`: used, with, product, message, in order.
pub const USES: [(i32, i32, i32, &str); 6] = [
    (
        POISON,
        FISH_FOOD,
        POISONED_FISH_FOOD,
        "You poison the fish food.",
    ),
    (6681, 6675, 6677, "You put the ground Guam into the box."),
    (6683, 6675, 6679, "You put the ground Seaweed into the box."),
    (
        6683,
        6677,
        FISH_FOOD,
        "You put the ground Seaweed into the box and make Fish Food.",
    ),
    (
        6681,
        6679,
        FISH_FOOD,
        "You put the ground Guam into the box and make Fish Food.",
    ),
    (6668, 401, 6669, "You place the seaweed in the bowl."),
];

/// `FishFoodUses.usables`: the handler's allowed nodes.
pub fn usables() -> Vec<i32> {
    USES.iter().map(|u| u.0).collect()
}

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// `addHandler(with, ITEM_TYPE, this)`.
    fn ff_add_handler(&mut self, with: i32) -> Result<()>;
    /// `player.getPulseManager().run(new Pulse(1, player) {...})`: [`pulse`]
    /// once, a tick later (it always answers true).
    fn ff_pulse_run(
        &mut self,
        player: &NodeHandle,
        used: i32,
        with: i32,
        product: Option<i32>,
    ) -> Result<()>;
    /// `player.getPacketDispatch().sendMessage(null)`: `msgFor` of a pair no
    /// use names.
    fn ff_message_null(&mut self, player: &NodeHandle) -> Result<()>;
}

/// `newInstance(arg)`: a handler at each use's `with`.
pub fn new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    for (_, with, _, _) in USES {
        Host::ff_add_handler(host, with)?;
    }
    Ok(())
}

fn product_for(used: i32, with: i32) -> Option<i32> {
    USES.iter()
        .find(|u| u.0 == used && u.1 == with)
        .map(|u| u.2)
}

fn message_for(used: i32, with: i32) -> Option<&'static str> {
    USES.iter()
        .find(|u| u.0 == used && u.1 == with)
        .map(|u| u.3)
}

/// `handle(event)`: the product made (`new Item(product)`, when there is
/// one), then the pulse run.
pub fn handle<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    used: i32,
    with: i32,
) -> Result<bool> {
    let product = product_for(used, with);
    if let Some(id) = product {
        dsl::Host::new_item_amount(host, id, 1)?;
    }
    Host::ff_pulse_run(host, player, used, with, product)?;
    Ok(true)
}

/// The pulse's `pulse()`: true.
pub fn pulse<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    used: i32,
    with: i32,
    product: Option<i32>,
) -> Result<bool> {
    let with_item = dsl::Host::new_item_amount(host, with, 1)?;
    let used_item = dsl::Host::new_item_amount(host, used, 1)?;
    let mut all = true;
    for item in [&with_item, &used_item] {
        if !Remove::container_remove_fire(host, player, Container::Inventory, item, false)? {
            all = false;
        }
    }
    Remove::container_update(host, player, Container::Inventory)?;
    if all {
        content::Services::animate(host, Actor::Player(player), Anim::new(ANIMATION))?;
        match message_for(used, with) {
            Some(line) => {
                let dispatch = d::Host::dispatch(host, player)?;
                dsl::Host::dispatch_message(host, dispatch, text(line))?;
            }
            None => Host::ff_message_null(host, player)?,
        }
        // `add(product)`: the item made in handle (null when none).
        let id = product.ok_or(Error::Null)?;
        let item = content::lumbridge::tutors::Host::constant_item(host, id, 1)?;
        content::Services::container_add(host, player, Container::Inventory, &item)?;
        Rm::lock_player(host, player, 2)?;
    }
    Ok(true)
}
