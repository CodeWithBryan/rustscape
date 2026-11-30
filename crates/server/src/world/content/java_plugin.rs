//! The calls a Java `DialoguePlugin` subclass makes on its own fields, for
//! content ported from Java plugins (the Lumbridge skill tutors, ...): the
//! `npc = (NPC) args[0]` of `open`, and `interpreter.sendDialogues`,
//! `sendOptions`, `sendItemMessage` and `sendDoubleItemMessage` on the
//! plugin's `interpreter` field. Each is the dialogue library's body
//! (world/dialogue); nothing here is a service.
//!
//! The plugin's `player`, `npc` and `interpreter` are Java fields: a null
//! `interpreter` fails the call (NullPointerException), and a null `player`
//! or `npc` passed as the speaking entity fails inside sendDialogues, as the
//! library does.
use crate::world::dialogue::{
    Arg, Entity, Error, FacialExpression, Host, Interpreter, Lines, Plugin, Result, text,
};

/// `npc = (NPC) args[0]`: no argument is an ArrayIndexOutOfBoundsException,
/// a null argument stores null, anything but an NPC is a ClassCastException.
pub fn npc_arg<H: Host>(this: &Plugin<H>, args: &[Arg<H>]) -> Result<()> {
    let npc = match args.first().ok_or(Error::Index)? {
        Arg::Npc(npc) => Some(npc.clone()),
        Arg::Null => None,
        _ => return Err(Error::Cast),
    };
    this.set_npc(npc);
    Ok(())
}

/// An `Item` passed in `open(id, args...)` (CowMilkingPlugin-style callers,
/// the kit's `openArgs`): the dialogue library has no Item argument, so it
/// travels as an [`Arg::Object`] named "Item" that [`item_arg`] casts back.
pub fn item_value<H: Host>(item: H::Item) -> Arg<H> {
    Arg::Object("Item", std::sync::Arc::new(item))
}

/// `(Item) args[i]`: out of range is an ArrayIndexOutOfBoundsException, a
/// null argument is null, anything but an [`item_value`] is a
/// ClassCastException.
pub fn item_arg<H: Host>(args: &[Arg<H>], i: usize) -> Result<Option<H::Item>> {
    match args.get(i).ok_or(Error::Index)? {
        Arg::Null => Ok(None),
        Arg::Object("Item", value) => value
            .downcast_ref::<H::Item>()
            .cloned()
            .map(Some)
            .ok_or(Error::Cast),
        _ => Err(Error::Cast),
    }
}

/// `(Boolean) args[i]` unboxed (Java `(boolean)`, Kotlin `as Boolean`): out
/// of range is an ArrayIndexOutOfBoundsException, null a
/// NullPointerException, anything but a boolean a ClassCastException.
pub fn bool_arg<H: Host>(args: &[Arg<H>], i: usize) -> Result<bool> {
    match args.get(i).ok_or(Error::Index)? {
        Arg::Bool(v) => Ok(*v),
        Arg::Null => Err(Error::Null),
        _ => Err(Error::Cast),
    }
}

/// `(Integer) args[i]` unboxed: as [`bool_arg`], for an int.
pub fn int_arg<H: Host>(args: &[Arg<H>], i: usize) -> Result<i32> {
    match args.get(i).ok_or(Error::Index)? {
        Arg::Int(v) => Ok(*v),
        Arg::Null => Err(Error::Null),
        _ => Err(Error::Cast),
    }
}

/// A `String...` array of literal lines.
pub fn lines(values: &[&str]) -> Lines {
    Lines::new(values.iter().map(|v| Some(text(v))).collect())
}

/// The plugin's `interpreter` field.
fn interpreter<H: Host>(this: &Plugin<H>) -> Result<Interpreter<H>> {
    this.interpreter().ok_or(Error::Null)
}

/// `interpreter.sendDialogues(npc, expression, messages...)`, the plugin's
/// `npc` field speaking. `None` is a null FacialExpression.
pub fn npc<H: Host>(
    host: &mut H,
    this: &Plugin<H>,
    expression: Option<FacialExpression>,
    messages: &Lines,
) -> Result<()> {
    let interpreter = interpreter(this)?;
    let entity = this.npc().map(Entity::Npc);
    let expression = FacialExpression::or_unset(expression);
    interpreter.send_dialogues_for(host, entity.as_ref(), expression, messages)?;
    Ok(())
}

/// `interpreter.sendDialogues(player, expression, messages...)`, the
/// plugin's `player` field speaking.
pub fn player<H: Host>(
    host: &mut H,
    this: &Plugin<H>,
    expression: Option<FacialExpression>,
    messages: &Lines,
) -> Result<()> {
    let interpreter = interpreter(this)?;
    let entity = this.player().map(Entity::Player);
    let expression = FacialExpression::or_unset(expression);
    interpreter.send_dialogues_for(host, entity.as_ref(), expression, messages)?;
    Ok(())
}

/// `interpreter.sendOptions(title, options...)` with a literal title.
pub fn options<H: Host>(
    host: &mut H,
    this: &Plugin<H>,
    title: &str,
    options: &[&str],
) -> Result<()> {
    interpreter(this)?.send_options(host, Some(text(title)), &lines(options))?;
    Ok(())
}

/// `interpreter.sendItemMessage(id, message)`.
pub fn item<H: Host>(host: &mut H, this: &Plugin<H>, id: i32, message: &str) -> Result<()> {
    interpreter(this)?.send_item_message_id(host, id, &lines(&[message]))?;
    Ok(())
}

/// `interpreter.sendDoubleItemMessage(first, second, message)`.
pub fn double_item<H: Host>(
    host: &mut H,
    this: &Plugin<H>,
    first: i32,
    second: i32,
    message: &str,
) -> Result<()> {
    interpreter(this)?.send_double_item_message_ids(host, first, second, &lines(&[message]))?;
    Ok(())
}
