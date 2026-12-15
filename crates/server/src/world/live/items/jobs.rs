//! The jobs system in the live world (`world::jobs`, corpus `fixtures/jobs`,
//! docs/jobs.md): JobManager's login listener (the players' managers in
//! [`JobsWorld`], kept in `Inner` for the save), its BoneBuried and
//! NPCKilled hooks ([`super::super::events::LiveHook::JobsBoneBuried`],
//! `JobsNpcKilled`), its PersistPlayer save (super::super::inner's `Rest`),
//! WorkForInteractionListener's "work-for" on the thirteen employers,
//! TaskListReadListener's "read" on the task list and the two dialogue
//! files ([`JobFile`]), each if the content scan names the class.
//!
//! Answered differently, by name (docs/jobs.md):
//! - ServerStore's "daily-jobs-tracking": this world's, in memory
//!   ([`JobsWorld::store`]): it starts empty (the live world reads no
//!   start-up store), is never saved and never cleared (the daily reset,
//!   `ServerStore.clearDailyEntries`, is not ported).
//! - `player.isArtificial`: no live player is artificial (the bots are not
//!   ported).
//! - The ContentAPI members (items, levels, borders) are the ported
//!   ContentAPI over the live binding (`LiveApi`); its three dialogue
//!   senders (sendDialogue, sendItemDialogue, sendNPCDialogue) split the
//!   message as ContentAPI does and call the live interpreter, since
//!   `LiveApi` answers no DialogueInterpreter member.
use super::super::{
    events::{LiveEvent, LiveHook},
    host::Live,
};
use super::{Node, P};
use crate::world::{
    content_api::{self as api},
    dialogue::{self as d, Arg, FacialExpression, File, FileBody, Target, TopicData},
    entity_events::EventClass,
    interaction_listeners::{self as listeners, Function, FunctionKind},
    jobs::{self as jobs, Error, Expr, FileKind, JobType, Manager, Result, Topic},
};
use std::collections::{BTreeMap, HashMap};

/// `splitLines(message, 54)` as the interpreter's lines.
fn split(message: &str) -> Result<d::Lines> {
    let lines = api::ui::split_lines(message, 54).map_err(|e| Error::Binding(format!("{e:?}")))?;
    Ok(d::Lines::new(
        lines.iter().map(|l| Some(d::text(l))).collect(),
    ))
}

/// The players' managers (the "job-manager" attribute) and the archive.
#[derive(Default)]
pub struct JobsWorld {
    pub managers: HashMap<crate::world::player_walk::Node, Manager>,
    pub store: BTreeMap<String, i32>,
}

/// The listeners' lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobsOn {
    WorkFor,
    Read,
}
impl crate::world::component_objects::NativeObject for JobsOn {}

/// The manager's PersistPlayer hook index in the scan.
pub fn hook_index() -> Option<usize> {
    crate::startup::scan::section("listeners.persistPlayer")
        .iter()
        .position(|class| *class == jobs::MANAGER_CLASS)
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

fn expression(e: Expr) -> FacialExpression {
    match e {
        Expr::Asking => FacialExpression::Asking,
        Expr::Happy => FacialExpression::Happy,
        Expr::HalfAsking => FacialExpression::HalfAsking,
        Expr::HalfGuilty => FacialExpression::HalfGuilty,
    }
}

/// `jobs::Host` over the live world, with the file being handled.
pub struct LiveJobs<'a> {
    pub live: &'a mut Live,
    file: Option<File<Live>>,
}

impl<'a> LiveJobs<'a> {
    pub fn new(live: &'a mut Live) -> Self {
        Self { live, file: None }
    }
    fn api<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut super::super::ported::content_api::LiveApi<'_>,
            &super::super::ported::content_api::Node,
        ) -> api::Result<T>,
    ) -> Result<T> {
        let node = self.live.content_api_player(&p.0).map_err(fail)?;
        let result = self.live.with_content_api(|h| f(h, &node)).map_err(fail);
        self.live.inner.drain(p);
        result
    }
    fn file(&self) -> Result<File<Live>> {
        self.file
            .clone()
            .ok_or_else(|| Error::Binding("a dialogue file sender outside a file".into()))
    }
    fn sent<T>(&mut self, p: &P, r: d::Result<T>) -> Result<()> {
        self.live.inner.drain(p);
        r.map(|_| ()).map_err(|e| match e {
            d::Error::Null => Error::Null,
            other => fail(other),
        })
    }
}

impl jobs::Host for LiveJobs<'_> {
    type P = P;
    type N = P;
    fn artificial(&mut self, _: &P) -> Result<bool> {
        Ok(false)
    }
    fn stored_manager(&mut self, p: &P) -> Result<Option<Manager>> {
        Ok(self.live.inner.jobs.managers.get(&p.node()).copied())
    }
    fn put_manager(&mut self, p: &P, m: Manager) -> Result<()> {
        self.live.inner.jobs.managers.insert(p.node(), m);
        Ok(())
    }
    fn store_new_manager(&mut self, p: &P) -> Result<()> {
        self.live
            .inner
            .jobs
            .managers
            .insert(p.node(), Manager::default());
        Ok(())
    }
    fn hook_bone_buried(&mut self, p: &P) -> Result<()> {
        self.live
            .inner
            .hook_entity(p.node(), EventClass::BoneBury, LiveHook::JobsBoneBuried);
        Ok(())
    }
    fn hook_npc_killed(&mut self, p: &P) -> Result<()> {
        self.live
            .inner
            .hook_entity(p.node(), EventClass::NpcKill, LiveHook::JobsNpcKilled);
        Ok(())
    }
    fn username(&mut self, p: &P) -> Result<String> {
        Ok(self.live.inner.slot(p).name.clone())
    }
    fn stat_level(&mut self, p: &P, skill: i32) -> Result<i32> {
        self.api(p, |h, n| api::services::get_stat_level(h, n, skill))
    }
    fn store_int(&mut self, key: &str) -> Result<i32> {
        Ok(*self.live.inner.jobs.store.get(key).unwrap_or(&0))
    }
    fn store_put(&mut self, key: &str, value: i32) -> Result<()> {
        self.live.inner.jobs.store.insert(key.to_owned(), value);
        Ok(())
    }
    fn kotlin_random(&mut self, bound: i32) -> Result<i32> {
        self.live
            .inner
            .generators
            .thread_local
            .next_int(bound)
            .ok_or_else(|| fail("Random.Default.nextInt"))
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        if max <= 0 {
            return Ok(0);
        }
        self.live
            .inner
            .generators
            .shared_next_int(max)
            .ok_or_else(|| fail("RandomFunction.RANDOM.nextInt"))
    }
    fn npc_id(&mut self, npc: &P) -> Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .map(|row| row.id)
            .ok_or(Error::Null)
    }
    fn dispatch_assignment(&mut self, p: &P, job_type: JobType, npc: &P) -> Result<()> {
        let event = LiveEvent::JobAssignment {
            job_type: job_type.ordinal(),
            npc: npc.node(),
        };
        self.live
            .entity_event(&p.0, event)
            .map_err(|e| Error::Binding(format!("JobAssignmentEvent: {e}")))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        let definition = self.live.inner.items.for_id(id);
        let name = definition.read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn npc_name(&mut self, id: i32) -> Result<String> {
        let definition = self.live.npc_definition(id).map_err(Error::Binding)?;
        let name = definition.read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn amount_in_inventory(&mut self, p: &P, id: i32) -> Result<i32> {
        self.api(p, |h, n| api::items::amount_in_inventory(h, n, id))
    }
    fn remove_item(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        // removeItem(player, Item(id, amount)).
        self.api(p, |h, n| {
            let item = api::new_item(h, id, amount, 1000)?;
            api::items::remove_item(h, n, &api::Value::Node(item), api::Container::Inventory)
        })
    }
    fn add_item(&mut self, p: &P, id: i32) -> Result<bool> {
        self.api(p, |h, n| {
            api::items::add_item(h, n, id, 1, api::Container::Inventory)
        })
    }
    fn add_item_or_drop(&mut self, p: &P, id: i32, amount: i32) -> Result<()> {
        self.api(p, |h, n| api::items::add_item_or_drop(h, n, id, amount))
    }
    fn has_an_item(&mut self, p: &P, id: i32) -> Result<bool> {
        self.api(p, |h, n| {
            api::items::has_an_item(h, n, &[id], false, false).map(|c| c.exists())
        })
    }
    fn in_borders(&mut self, p: &P, b: [i32; 4]) -> Result<bool> {
        self.api(p, |h, n| {
            api::world::in_borders(h, n, [b[0], b[1], b[2], b[3], 0])
        })
    }
    fn set_attribute_int(&mut self, p: &P, key: &str, value: i32) -> Result<()> {
        self.live
            .inner
            .canonical(p)
            .player
            .attributes()
            .set_integer(key, value);
        Ok(())
    }
    fn attribute_int(&mut self, p: &P, key: &str, default: i32) -> Result<i32> {
        use crate::player::attributes::AttributeValue;
        match self.live.inner.canonical(p).player.attributes().get(key) {
            None => Ok(default),
            Some(AttributeValue::Int(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
    // ContentAPI's sendDialogue, sendItemDialogue and sendNPCDialogue: the
    // message split as `splitLines(message, 54)`, then the interpreter's
    // sendDialogue, sendItemMessage(Int) and sendDialogues(npc, NEUTRAL,
    // false) (the live ContentAPI binding answers no DialogueInterpreter
    // member).
    fn send_dialogue(&mut self, p: &P, message: &str) -> Result<()> {
        let lines = split(message)?;
        let interpreter = self.live.interpreter_of(p);
        let sent = interpreter.send_dialogue(self.live, Some(&lines));
        self.sent(p, sent)
    }
    fn send_item_dialogue(&mut self, p: &P, id: i32, message: &str) -> Result<()> {
        let lines = split(message)?;
        let interpreter = self.live.interpreter_of(p);
        let sent = interpreter.send_item_message_id(self.live, id, &lines);
        self.sent(p, sent)
    }
    fn send_npc_dialogue(&mut self, p: &P, npc: i32, message: &str) -> Result<()> {
        let lines = split(message)?;
        let interpreter = self.live.interpreter_of(p);
        let neutral = FacialExpression::Neutral.animation_id();
        let sent = interpreter.send_dialogues(self.live, npc, neutral, false, &lines);
        self.sent(p, sent)
    }
    fn open_dialogue(&mut self, p: &P, file: FileKind, npc: &P) -> Result<()> {
        // openDialogue(player, file, npc): close, then open the file.
        let interpreter = self.live.interpreter_of(p);
        let closed = interpreter.close(self.live).map(|_| ());
        self.sent(p, closed)?;
        let file = File::new(JobFile(file));
        let opened = interpreter.open_file(self.live, Some(&file), &[Arg::Npc(npc.clone())]);
        self.sent(p, opened)
    }
    fn npcl(&mut self, p: &P, message: &str) -> Result<()> {
        let file = self.file()?;
        let sent = file.npcl_plain(self.live, Some(&d::text(message)));
        self.sent(p, sent)
    }
    fn playerl(&mut self, p: &P, expr: Option<Expr>, message: &str) -> Result<()> {
        let file = self.file()?;
        let m = d::text(message);
        let sent = match expr {
            Some(e) => file.playerl(self.live, Some(expression(e)), Some(&m)),
            None => file.playerl_plain(self.live, Some(&m)),
        };
        self.sent(p, sent)
    }
    fn file_dialogue(&mut self, p: &P, message: &str) -> Result<()> {
        let file = self.file()?;
        let lines = d::Lines::new(vec![Some(d::text(message))]);
        let sent = file.dialogue(self.live, &lines);
        self.sent(p, sent)
    }
    fn show_topics(&mut self, p: &P, topics: &[Topic]) -> Result<Option<i32>> {
        let file = self.file()?;
        let list: Vec<d::Topic<Live>> = topics
            .iter()
            .map(|t| {
                d::Topic::new(TopicData {
                    expr: expression(t.expr),
                    text: d::text(t.text),
                    to_stage: Target::Stage(t.to_stage),
                    skip_player: t.skip_player,
                    show_condition: t.show,
                })
            })
            .collect();
        let shown = file.show_topics(self.live, &list, None);
        self.sent(p, shown)?;
        // With one shown topic the file went to its stage: the handler's
        // stage follows it.
        let valid: Vec<&Topic> = topics.iter().filter(|t| t.show != Some(false)).collect();
        Ok(match valid.as_slice() {
            [one] => topics
                .iter()
                .find(|t| t.text == one.text)
                .map(|t| t.to_stage),
            _ => None,
        })
    }
}

fn dialogue_error(kind: FileKind, e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        other => d::Error::Binding(format!("{}: {other:?}", kind.class())),
    }
}

/// StartJobDialogueFile or CheckJobDialogueFile: the stage is the file's.
pub struct JobFile(pub FileKind);
impl FileBody<Live> for JobFile {
    fn class_name(&self) -> &str {
        self.0.class()
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> d::Result<()> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let npc = this.npc();
        let mut stage = this.stage(host)?;
        let mut h = LiveJobs {
            live: host,
            file: Some(this.clone()),
        };
        let result = jobs::file_handle(&mut h, &p, self.0, npc.as_ref(), &mut stage);
        host.inner.drain(&p);
        this.set_stage(host, stage)?;
        result.map_err(|e| dialogue_error(self.0, e))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// WorkForInteractionListener's and TaskListReadListener's
    /// `defineListeners` (scan.contentInterfaces).
    pub fn install_jobs(&mut self) -> std::result::Result<(), String> {
        let content = crate::startup::scan::section("scan.contentInterfaces");
        let casing = super::super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let option = |o: &str| -> Vec<u16> { o.encode_utf16().collect() };
        if content.contains(&jobs::WORK_FOR_CLASS) {
            registry
                .add_ids(
                    &casing,
                    &jobs::employer_ids(),
                    listeners::Kind::Npc.ordinal(),
                    &[option("work-for")],
                    Function::new(FunctionKind::On, jobs::WORK_FOR_LAMBDA, JobsOn::WorkFor),
                )
                .map_err(|e| format!("{}: {e:?}", jobs::WORK_FOR_CLASS))?;
        }
        if content.contains(&jobs::TASK_LIST_CLASS) {
            registry
                .add(
                    &casing,
                    jobs::TASK_LIST,
                    listeners::Kind::Item.ordinal(),
                    &[option("read")],
                    Function::new(FunctionKind::On, jobs::READ_LAMBDA, JobsOn::Read),
                )
                .map_err(|e| format!("{}: {e:?}", jobs::TASK_LIST_CLASS))?;
        }
        Ok(())
    }

    /// A listener lambda `(player, node)`.
    pub fn jobs_on(
        &mut self,
        lambda: JobsOn,
        player: &Node,
        node: &Node,
    ) -> std::result::Result<bool, String> {
        let Node::Player(player) = player else {
            return Err("jobs: a node that is not a player".into());
        };
        let p = P(player.clone());
        let mut host = LiveJobs::new(self);
        let handled = match (lambda, node) {
            (JobsOn::WorkFor, Node::Npc(npc)) => jobs::work_for(&mut host, &p, &P(npc.clone())),
            // `node as NPC`.
            (JobsOn::WorkFor, _) => Err(Error::Cast),
            (JobsOn::Read, _) => jobs::read_task_list(&mut host, &p),
        };
        self.inner.drain(&p);
        handled.map_err(|e| format!("jobs: {e:?}"))
    }

    /// JobManager.login(player).
    pub fn jobs_login(&mut self, p: &P) -> std::result::Result<(), String> {
        let result = jobs::login(&mut LiveJobs::new(self), p);
        result.map_err(|e| format!("JobManager.login: {e:?}"))
    }

    /// The BoneBuried hook's `process`.
    pub fn jobs_bone_buried(&mut self, p: &P, bone: i32) -> std::result::Result<(), String> {
        let result = jobs::bone_buried(&mut LiveJobs::new(self), p, bone);
        self.inner.drain(p);
        result.map_err(|e| format!("JobManager's BoneBuried hook: {e:?}"))
    }

    /// The NPCKilled hook's `process`.
    pub fn jobs_npc_killed(
        &mut self,
        p: &P,
        npc: crate::world::player_walk::Node,
    ) -> std::result::Result<(), String> {
        let id = self
            .inner
            .npcs
            .rows
            .get(&npc)
            .map(|row| row.id)
            .ok_or("JobManager's NPCKilled hook: an NPC that is gone")?;
        let result = jobs::npc_killed(&mut LiveJobs::new(self), p, id);
        result.map_err(|e| format!("JobManager's NPCKilled hook: {e:?}"))
    }
}
