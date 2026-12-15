//! The farmers' protection in the live world (`world::farming::farmers`,
//! corpus `fixtures/farming`): FarmerPayOptionHandler's `on(IntType.NPC,
//! ...)` listeners (registered at boot in the class scan's order,
//! super::everyday) and FarmerPayOptionDialogue as a native DialogueFile
//! of the player's interpreter.
//!
//! [`Talk`] is answered by the patch handlers' host (super::farming::Farm)
//! with the file being handled: its stage, its NPC and player lines, its
//! topics and plain dialogue, the item definitions' notes, the quest
//! repository's Jungle Potion stage and the appearance's gender.
//! `attemptPay` opens the dialogue after its patch map is put back, as the
//! file's first `handle` reads that map.
use super::{
    super::{P, host::Live},
    farming::Farm,
};
use crate::world::{
    content::java_plugin::lines,
    dialogue::{
        self as d, Arg, FacialExpression, File, FileBody, Target, Topic as DTopic, TopicData,
    },
    farming::{
        Error, Result,
        farmers::{self, Expression, PayDialogue, Talk, Topic},
        leprechaun::Noting,
    },
};
use std::sync::Mutex;

/// One of FarmerPayOptionHandler's `on` lambdas: the patch index it pays for.
#[derive(Clone, Copy, Debug)]
pub struct FarmerPay(pub usize);
impl crate::world::component_objects::NativeObject for FarmerPay {}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

fn expression(e: Expression) -> FacialExpression {
    match e {
        Expression::Neutral => FacialExpression::Neutral,
        Expression::Happy => FacialExpression::Happy,
        Expression::Asking => FacialExpression::Asking,
    }
}

impl Farm<'_, '_> {
    fn file(&self) -> Result<File<Live>> {
        self.farm.live.round.farming.file.clone().ok_or(Error::Null)
    }
    fn player_handle(&self) -> d::NodeHandle {
        self.farm.p.0.clone()
    }
}

impl Talk for Farm<'_, '_> {
    fn stage(&mut self) -> Result<i32> {
        let file = self.file()?;
        file.stage(self.farm.live).map_err(fail)
    }
    fn set_stage(&mut self, stage: i32) -> Result<()> {
        let file = self.file()?;
        file.set_stage(self.farm.live, stage).map_err(fail)
    }
    fn npc(&mut self, e: Option<Expression>, text: &[&str]) -> Result<()> {
        let file = self.file()?;
        let live = &mut *self.farm.live;
        match e {
            None => file.npc_lines(live, &lines(text)),
            Some(e) => file.npc_expr(live, Some(expression(e)), &lines(text)),
        }
        .map(|_| ())
        .map_err(fail)
    }
    fn player(&mut self, e: Option<Expression>, text: &[&str]) -> Result<()> {
        let file = self.file()?;
        file.player_expr(self.farm.live, e.map(expression), &lines(text))
            .map(|_| ())
            .map_err(fail)
    }
    fn show_topics(&mut self, topics: &[Topic], title: &str) -> Result<bool> {
        let file = self.file()?;
        let topics: Vec<DTopic<Live>> = topics
            .iter()
            .map(|t| {
                DTopic::new(TopicData {
                    expr: expression(t.expression),
                    text: d::text(t.text),
                    to_stage: Target::Stage(t.stage),
                    skip_player: t.skip_player,
                    show_condition: None,
                })
            })
            .collect();
        file.show_topics(self.farm.live, &topics, Some(&d::text(title)))
            .map_err(fail)
    }
    fn plain_dialogue(&mut self, text: &[&str]) -> Result<()> {
        let file = self.file()?;
        file.dialogue(self.farm.live, &lines(text)).map_err(fail)
    }
    fn noting(&mut self, id: i32) -> Result<Noting> {
        let definition = self.farm.live.inner.items.for_id(id);
        let d = definition.read();
        Ok(Noting {
            unnoted: d.unnoted,
            note_id: d.note_id,
        })
    }
    fn jungle_potion_stage(&mut self) -> Result<i32> {
        // getQuestStage(player, Quests.JUNGLE_POTION).
        let player = self.player_handle();
        <Live as crate::world::dialogue_dsl::Host>::quest_stage(
            self.farm.live,
            &player,
            "JUNGLE_POTION",
        )
        .map_err(fail)
    }
    fn is_male(&mut self) -> Result<bool> {
        let player = self.player_handle();
        <Live as d::Host>::is_male(self.farm.live, &player).map_err(fail)
    }
    fn open_pay_dialogue(&mut self, dialogue: PayDialogue, _: i32) -> Result<()> {
        // Opened by Live::farmer_pay once the patch map is back.
        self.farm.live.round.farming.opened = Some(dialogue);
        Ok(())
    }
}

/// FarmerPayOptionDialogue as a DialogueFile of the native interpreter.
pub struct PayFile(Mutex<PayDialogue>);

impl FileBody<Live> for PayFile {
    fn class_name(&self) -> &str {
        farmers::DIALOGUE_CLASS
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> d::Result<()> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut dialogue = *self.0.lock().unwrap_or_else(|e| e.into_inner());
        let before = host.round.farming.file.replace(this.clone());
        let result = host.with_farm(&p, None, |h, crops| dialogue.handle(h, crops));
        host.round.farming.file = before;
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = dialogue;
        result.map_err(|e| d::Error::Binding(format!("{}: {e:?}", farmers::DIALOGUE_SIMPLE_NAME)))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// FarmerPayOptionHandler's lambda: `attemptPay(player, node, index)`.
    pub fn farmer_pay(&mut self, p: &P, npc: &P, index: usize) -> Result<bool> {
        let id = self
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .map(|row| row.id)
            .ok_or(Error::Null)?;
        let Some(fp) = farmers::pay_target(id, index)? else {
            return Ok(false);
        };
        self.round.farming.opened = None;
        let paid = self.with_farm(p, None, |h, crops| farmers::attempt_pay(h, crops, fp, id))?;
        if let Some(dialogue) = self.round.farming.opened.take() {
            // openDialogue(player, FarmerPayOptionDialogue(patch, true), npc).
            let file = File::new(PayFile(Mutex::new(dialogue)));
            let interpreter = self.interpreter_of(p);
            let opened = interpreter
                .open_file(self, Some(&file), &[Arg::Npc(npc.clone())])
                .map_err(fail);
            self.inner.drain(p);
            opened?;
        }
        Ok(paid)
    }
}

/// What GardenerDialoguePlugin asks of a player's patch
/// (`world::content::global::gardener_dialogue_plugin::Host`).
#[derive(Clone, Copy, Debug)]
pub enum GardenerPatch {
    /// `getPatchFor(player)`: added to the patch map when absent.
    Get,
    /// `patch.plantable != null`.
    Plantable,
    /// `patch.isGrown()`.
    Grown,
    /// `patch.clear()`.
    Clear,
}

impl Live {
    /// GardenerDialoguePlugin's patch calls over the player's CropGrowth
    /// patch map (each one `getPatchFor(player)` first, as the original's
    /// Patch is the map's).
    pub fn gardener_patch(
        &mut self,
        p: &P,
        fp: crate::world::farming::FarmingPatch,
        what: GardenerPatch,
    ) -> Result<bool> {
        self.with_farm(p, None, |h, crops| {
            let i = crops.get_patch(fp, true).ok_or(Error::Null)?;
            let patch = &mut crops.patches[i].1;
            Ok(match what {
                GardenerPatch::Get => true,
                GardenerPatch::Plantable => patch.plantable.is_some(),
                GardenerPatch::Grown => patch.is_grown(),
                GardenerPatch::Clear => {
                    patch.clear(h)?;
                    true
                }
            })
        })
    }

    /// `FarmerPayOptionDialogue(patch)` (quickPay false) as a native file.
    pub fn gardener_pay_file(fp: crate::world::farming::FarmingPatch) -> File<Live> {
        File::new(PayFile(Mutex::new(PayDialogue::new(fp, false))))
    }
}
