//! `PerfectJewelryHandler` (content/region/misthalin/varrock/quest/familycrest/PerfectJewelryHandler.kt): the
//! "perfect-jewelry" dialogue a perfect gold bar used on a furnace opens (PerfectJewelryOnUseHandler). With a perfect
//! gold bar and a ruby, the ring (with the ring mould) or the necklace (with the necklace mould) made.
//!
//! Checked against fixtures/perfect-jewelry-handler (oracle/perfect-jewelry-handler); docs/family-crest.md has the
//! scope.
use super::fc::{self, me, options, send};
use crate::world::{
    content::{self, Container},
    dialogue::{self as d, NodeHandle, Plugin, PluginBody, Registry, Result},
};

/// `DialogueInterpreter.getDialogueKey("perfect-jewelry")`'s name.
pub const DIALOGUE_KEY: &str = "perfect-jewelry";
/// The perfect gold bar, the ruby, the ring and necklace moulds, the perfect ruby ring and necklace.
const BAR: i32 = 2365;
const RUBY: i32 = 1603;
const RING_MOULD: i32 = 1592;
const NECKLACE_MOULD: i32 = 1597;
const RING: i32 = 773;
const NECKLACE: i32 = 774;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.familycrest.PerfectJewelryHandler",
    topic: "perfect-jewelry-handler",
    live: true,
};

/// `PerfectJewelryHandler`, the registered prototype (ClassScanner: `PerfectJewelryHandler()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(PerfectJewelryHandler)
}

/// `PerfectJewelryHandler`.
pub struct PerfectJewelryHandler;
impl PerfectJewelryHandler {
    /// The bar and the ruby removed (`remove(Item(2365), Item(1603))`), `made` added, its line sent.
    fn make<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        made: i32,
        said: &str,
    ) -> Result<()> {
        let p = me(this)?;
        fc::remove_items(host, &p, &[BAR, RUBY])?;
        let item = d::Host::new_item(host, made)?;
        fc::add(host, &p, &item)?;
        send(host, this, &[said])?;
        this.set_stage(1000);
        Ok(())
    }
    fn missing<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<()> {
        send(
            host,
            this,
            &["You do not have everything to make this item."],
        )?;
        this.set_stage(1000);
        Ok(())
    }
}
impl<H: content::Host> PluginBody<H> for PerfectJewelryHandler {
    fn class_name(&self) -> &str {
        "PerfectJewelryHandler"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        let key: Vec<u16> = DIALOGUE_KEY.encode_utf16().collect();
        Ok(vec![Registry::<H>::dialogue_key(&key)])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, PerfectJewelryHandler).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[d::Arg<H>]) -> Result<bool> {
        let p = me(this)?;
        if fc::contain_items(host, &p, Container::Inventory, &[BAR, RUBY])? {
            options(
                host,
                this,
                &["Craft perfect ruby ring", "Craft perfect ruby necklace"],
            )?;
            this.set_stage(1);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        match this.stage() {
            1 => {
                let p = me(this)?;
                match button {
                    1 => {
                        if fc::contain_items(
                            host,
                            &p,
                            Container::Inventory,
                            &[BAR, RUBY, RING_MOULD],
                        )? {
                            self.make(host, this, RING, "You made a perfect gold ring.")?;
                        } else {
                            self.missing(host, this)?;
                        }
                    }
                    2 => {
                        if fc::contain_items(host, &p, Container::Inventory, &[BAR, RUBY])?
                            && fc::contain_items(host, &p, Container::Inventory, &[NECKLACE_MOULD])?
                        {
                            self.make(host, this, NECKLACE, "You made a perfect gold necklace.")?;
                        } else {
                            self.missing(host, this)?;
                        }
                    }
                    _ => {}
                }
            }
            1000 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
