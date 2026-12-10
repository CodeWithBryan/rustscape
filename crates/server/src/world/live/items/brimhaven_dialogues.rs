//! CapnIzzyDialogue and PirateJackieDialogue in the live world
//! (`world::brimhaven_dialogues`, corpus `fixtures/brimhaven-dialogues`):
//! native DialogueFiles of the player's interpreter, opened by
//! BrimhavenListeners' handlers (super::agility) as `openDialogue(player,
//! file[, npc])` does.
//!
//! [`Talk`] answers the library's Host with the file being handled (its
//! stage, `npcl`, `playerl`, `options`, `end`), the interpreter's
//! `sendDialogues` for `sendNormalDialogue(NPC(id), ...)` and ContentAPI over
//! this world (attributes, the inventory, `sendItemDialogue`, `sendMessage`,
//! `openInterface`), `Skillcape.purchase` (super::super::skillcapes).
//! Refused by name: the AchievementDiary reward calls (not ported in this
//! world). The binding has
//! no JVM corpus of its own.
use super::super::{
    P,
    host::Live,
    ported::content_api::{LiveApi, Node as ApiNode},
};
use crate::world::{
    brimhaven_dialogues::{self as bd, Dialogue, Diary, Error, Expr, Host, Result},
    content::java_plugin::lines,
    content_api as api,
    dialogue::{self as d, Arg, FacialExpression, File, FileBody, text},
};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}

fn expression(e: Expr) -> FacialExpression {
    match e {
        Expr::Happy => FacialExpression::Happy,
        Expr::Angry => FacialExpression::Angry,
        Expr::Thinking => FacialExpression::Thinking,
        Expr::Neutral => FacialExpression::Neutral,
        Expr::HalfAsking => FacialExpression::HalfAsking,
        Expr::Amazed => FacialExpression::Amazed,
    }
}

/// The library's Host for one `handle` of a file.
struct Talk<'a> {
    live: &'a mut Live,
    file: File<Live>,
    p: P,
}

impl Talk<'_> {
    fn api<T>(
        &mut self,
        f: impl FnOnce(&mut LiveApi<'_>, &ApiNode) -> api::Result<T>,
    ) -> Result<T> {
        let node = self.live.content_api_player(&self.p.0).map_err(fail)?;
        let result = self.live.with_content_api(|h| f(h, &node)).map_err(fail);
        self.live.inner.drain(&self.p);
        result
    }
}

impl Host for Talk<'_> {
    fn stage(&mut self) -> Result<i32> {
        self.file.stage(self.live).map_err(fail)
    }
    fn set_stage(&mut self, stage: i32) -> Result<()> {
        self.file.set_stage(self.live, stage).map_err(fail)
    }
    fn playerl(&mut self, expr: Expr, msg: &str) -> Result<()> {
        self.file
            .playerl(self.live, Some(expression(expr)), Some(&text(msg)))
            .map(|_| ())
            .map_err(fail)
    }
    fn npcl(&mut self, id: Option<i32>, expr: Expr, msg: &str) -> Result<()> {
        let (live, e, m) = (&mut *self.live, Some(expression(expr)), text(msg));
        match id {
            None => self.file.npcl(live, e, Some(&m)),
            Some(id) => self.file.npcl_id(live, id, e, Some(&m)),
        }
        .map(|_| ())
        .map_err(fail)
    }
    fn options(&mut self, options: &[&str]) -> Result<()> {
        self.file
            .options(self.live, &lines(options), None)
            .map_err(fail)
    }
    fn normal_dialogue(&mut self, npc: i32, expr: Expr, text_lines: &[&str]) -> Result<()> {
        // sendNormalDialogue(NPC(id), expr, lines): the interpreter's
        // sendDialogues(entity, expr, lines), which shows
        // `npc.getShownNPC(player).getId()`. A fresh NPC of a definition
        // without child ids shows itself.
        let definition = self.live.npc_definition(npc).map_err(fail)?;
        if definition.read().child_npc_ids.is_some() {
            return refuse("NPC.getShownNPC of a fresh morphing NPC");
        }
        let interpreter = self.file.interpreter().ok_or(Error::Null)?;
        interpreter
            .send_dialogues(
                self.live,
                npc,
                FacialExpression::or_unset(Some(expression(expr))),
                false,
                &lines(text_lines),
            )
            .map(|_| ())
            .map_err(fail)
    }
    fn end(&mut self) -> Result<()> {
        self.file.end(self.live).map_err(fail)
    }
    fn attribute(&mut self, key: &str) -> Result<bool> {
        let key = key.to_owned();
        match self
            .api(move |h, p| api::state::get_attribute(h, p, &key, api::Value::Bool(false)))?
        {
            api::Value::Bool(v) => Ok(v),
            other => Err(Error::Binding(format!(
                "getAttribute: a Boolean expected, got {other:?}"
            ))),
        }
    }
    fn set_attribute(&mut self, key: &str) -> Result<()> {
        let key = key.to_owned();
        self.api(move |h, p| api::state::set_attribute(h, p, &key, &api::Value::Bool(true)))
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.api(|h, p| api::items::in_inventory(h, p, id, amount))
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.api(|h, p| {
            let item = api::new_item(h, id, amount, 1000)?;
            api::items::remove_item(h, p, &api::Value::Node(item), api::Container::Inventory)
        })
    }
    fn item_dialogue(&mut self, id: i32, message: &str) -> Result<()> {
        // `sendItemDialogue(player, id, msg)`: `Item(id)`, then
        // `dialogueInterpreter.sendItemMessage(item, *splitLines(msg))`.
        let item = crate::world::dialogue::Host::new_item(self.live, id).map_err(fail)?;
        let sent = self
            .live
            .content_send_item_dialogue(&self.p, &item, message)
            .map_err(fail);
        self.live.inner.drain(&self.p);
        sent
    }
    fn message(&mut self, message: &str) -> Result<()> {
        let message = message.to_owned();
        self.api(move |h, p| api::ui::send_message(h, p, &message))
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.api(|h, p| api::items::free_slots(h, p))
    }
    fn is_master(&mut self, skill: i32) -> Result<bool> {
        // Skillcape.isMaster: the static level is 99.
        let p = self.p.clone();
        let level =
            crate::world::combat_swing::Host::static_level(self.live, &p, skill).map_err(fail)?;
        Ok(level == 99)
    }
    fn purchase(&mut self, skill: i32) -> Result<()> {
        // Skillcape.purchase (super::super::skillcapes); its answer is not read.
        let p = self.p.clone();
        self.live
            .purchase_skillcape(&p, skill)
            .map(drop)
            .map_err(fail)
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.api(|h, p| api::ui::open_interface(h, p, id))
    }
    fn diary(&mut self, call: Diary) -> Result<bool> {
        refuse(&format!("AchievementDiary.{} (diary rewards)", call.name()))
    }
}

/// One of the two files as a DialogueFile of the native interpreter.
pub struct BrimFile(pub Dialogue);

impl FileBody<Live> for BrimFile {
    fn class_name(&self) -> &str {
        self.0.class()
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, button: i32) -> d::Result<()> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut talk = Talk {
            live: host,
            file: this.clone(),
            p: p.clone(),
        };
        let handled = bd::handle(&mut talk, self.0, button);
        host.inner.drain(&p);
        handled.map_err(|e| match e {
            Error::Null => d::Error::Null,
            Error::Binding(text) => d::Error::Binding(format!("{}: {text}", self.0.class())),
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// `openDialogue(player, file)` or `openDialogue(player, file, npc)`.
    pub fn open_brimhaven_dialogue(
        &mut self,
        p: &P,
        dialogue: Dialogue,
        npc: Option<&P>,
    ) -> Result<()> {
        let file = File::new(BrimFile(dialogue));
        let interpreter = self.interpreter_of(p);
        let args: Vec<Arg<Live>> = npc.map(|n| Arg::Npc(n.clone())).into_iter().collect();
        let opened = interpreter
            .open_file(self, Some(&file), &args)
            .map(|_| ())
            .map_err(fail);
        self.inner.drain(p);
        opened
    }
}
