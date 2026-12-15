"""Lay out a content port (docs/content-porting.md).

    python tools/content_scaffold.py dialogue content/region/misthalin/lumbridge/dialogue/DonieDialogue.kt
    cargo xtask content-scaffold dialogue <source>          (the same, through xtask)

`dialogue` is for a DialoguePlugin / DialogueLabeller / DialogueBuilderFile source. It writes, for topic T (the
first class's name in kebab case) and module M (snake case) in area A (the source's place: its city, its kingdom
for a kingdom's dialogue/quest/handlers/diary folder, or content/<folder> outside region; `area_of`), only files of
the port's own:

    oracle/T/generate.py            the oracle: the source compiled unchanged over the dialogue content kit
    oracle/T/cases.py               an empty corpus with the actions the kit offers, ready to fill
    oracle/ci.d/T.toml              its CI entry (tools/run_oracles.py reads every fragment after oracle/ci.toml)
    crates/server/src/world/content/A/M.rs
                                    the native module: the classes as PluginBody/Conversation stubs, their ids, its
                                    `pub const PORT` (live: false) and, only if the source calls something outside the
                                    dialogue library that no shared service answers, a `Host` trait of those calls
    docs/T.md                       the port's document, with the scope and the services to fill in
and one sorted line, `pub mod M;`, in world/content/A/mod.rs. The registry, the replay test
(`suite::content_dialogues::A::M`) and the union `content::Host` are generated from the module by
crates/server/build.rs. Only a port with its own `Host` also writes oracle/content-kit/hosts.rs (a block at its
marker) and crates/server/src/world/live/ported/M.rs (each answer refuses until written) with its `mod` line: move
such calls to a shared service instead where other content will need them (docs/content-porting.md). It then runs
the generator once (unless --no-generate), which shows the source compiles over the kit. The empty corpus is not a
port: `--check` and the replay refuse it (no designed cases, a TODO scope) until the cases are written. The live
world registers the class only once its `PORT` says `live: true`, set by hand. It prints a live_world scenario
template (crates/server/tests/live_dialogues/) with the NPC's start-up spawn. Nothing is overwritten without --force.

`generic` (an InteractionListener, an option handler, anything else) writes the native module (its `Host` trait is
not joined to `content::Host`), the area registration and the docs stub, and lists the outside calls: the kit has no
shared oracle layer, live answers or registration for those yet (see the recipe).

`quest` takes a registered quest class (its simple name, class name or source; parsed by tools/port_quests.py) and
lays out a quest port of the quest-content kit (docs/quest-kit.md): it lists every pinned source that names the
quest's Quests constant (with the lines, the classes and whether the class scan registers them) and the other quests
its dialogue reads, then writes the scanned DialoguePlugin's native module (as the dialogue kind, its PORT on the
quest's topic), one oracle oracle/T/ over the quest kit overlay for the quest class and that dialogue together, its
CI fragment and a scenario stub crates/server/tests/live_quests/M.toml. More than one scanned dialogue, a class the
scan does not register or a source it cannot parse stops it with the reason. Listeners are listed, not laid out.

Every generated file is UTF-8 with LF line endings.
"""
import argparse
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
SERVER = ROOT / 'reference/server/Server/src/main'

# Members of the dialogue library a content dialogue calls without leaving it: not services.
DIALOGUE_VOCABULARY = set('''
assignToIds label goto exec manual player npc playerl npcl item item2 iteml line options input afterClose open
openDialogue loadLabel DialogueOption ChatAnim FacialExpression showTopics Topic IfTopic sendDialogue sendDialogues
interpreter end stage handle newInstance getIds intArrayOf arrayOf listOf also apply let run with takeIf
sendNormalDialogue sendOptions sendChoices finish next increment getAndIncrement close init addOption loadFile
setStage getStage npcId buttonId optInput optButton face sendInputDialogue setUnclosable splitLines
String Int Boolean println printf format toString equals hashCode
'''.split())
KOTLIN_WORDS = set('if when for while return fun class object val var else is in as null true false this super '
                   'switch case catch synchronized do try throw new'.split())
CONSTANT_OBJECTS = {'NPCs', 'Items', 'Sounds', 'Animations', 'Graphics', 'Scenery', 'Components', 'Quests'}
# Calls a shared service already answers (content::Services in world/content/mod.rs, the shared lumbridge::tutors::Host,
# the dialogue host), each with a kit stand-in, a recording answer and a live answer: pattern (over the call with its
# whitespace removed) -> the service. docs/lumbridge-census.md lists the members the plain dialogues need; a call
# matched here needs no Host of the port's own.
SHARED_SERVICES = {
    r'GameWorld\.settings\?\.name': 'content::Services::settings_name',
    r'(core\.)?ServerConstants\.SERVER_NAME': 'content::Services::server_name',
    r'RandomFunction\.random\(.*\)': 'content::random_between / content::random_below (RANDOM.nextInt)',
    r'npc\.openShop\(.*\)': 'content::Services::open_shop',
    r'player\.getAchievementDiaryManager\(\)\.getDiary\(.*\)\.isComplete\(.*\)': 'content::Services::diary_is_complete',
    r'player\.getAchievementDiaryManager\(\)\.getDiary\(.*\)\.updateTask\(.*\)': 'content::Services::diary_update_task',
    r'player\.getInventory\(\)\.freeSlots\(\)': 'tutors::Host::free_slots',
    r'player\.getInventory\(\)\.contains\(.*\)': 'tutors::Host::inventory_contains',
    r'player\.getInventory\(\)\.containsItem\(.*\)': 'tutors::Host::contains_item',
    r'player\.getInventory\(\)\.remove\(.*\)': 'tutors::Host::inventory_remove',
    r'player\.getInventory\(\)\.add(\(.*\))?': 'tutors::Host::add_item',
    r'player\.getPacketDispatch\(\)\.sendMessage\(.*\)': 'tutors::dispatch_message (the dialogue host)',
    r'player\.getSkills\(\)\.getLevel\(.*\)': 'tutors::Host::skill_level',
    r'player\.getSkills\(\)\.getStaticLevel\(.*\)': 'tutors::Host::static_level',
    r'player\.getSkills\(\)\.getMasteredSkills\(\)': 'tutors::Host::mastered_skills',
    # The everyday services (content::Services; docs/content-porting.md, "Shared services").
    r'player\.(getBank|getEquipment|getBankPrimary|getBankSecondary)\(\)\.(add|remove|contains|containsItem|freeSlots|hasSpaceFor|getAmount|get)\(.*\)':
        'content::Services::container_* (content::Container)',
    r'player\.(inventory|bank|equipment)\.(add|remove|contains|containsItem|freeSlots|hasSpaceFor|getAmount)\(.*\)':
        'content::Services::container_* (content::Container)',
    r'(addItem|removeItem|addItemOrDrop|inInventory|inBank|inEquipment|amountInInventory|amountInBank|amountInEquipment|freeSlots|hasSpaceFor|hasAnItem)\(.*\)':
        'content::Services::api_<the same name> (ContentAPI over the live binding)',
    r'(npc|player)!*\.sendChat\(.*\)': 'content::Services::send_chat (refused live for a player)',
    r'sendChat\(.*\)': 'content::Services::api_send_chat',
    r'(npc|player)!*\.(animate|graphics|visualize)\(.*\)': 'content::Services::animate / graphics / visualize',
    r'(animate|visualize)\(.*\)': 'content::Services::api_animate / api_visualize',
    r'(setVarp|getVarp|setVarbit|getVarbit)\(.*\)': 'content::Services::set_varp / get_varp / set_varbit / get_varbit',
    r'player!*\.(getAttribute|setAttribute|removeAttribute)\(.*\)':
        'content::Services::attribute / put_attribute / remove_attribute_key',
    r'(getAttribute|setAttribute|removeAttribute)\(.*\)':
        'content::Services::api_get_attribute / api_set_attribute / api_remove_attribute',
    r'(openInterface|closeInterface)\(.*\)': 'content::Services::api_open_interface / api_close_interface',
    r'sendMessage\(.*\)': 'content::Services::api_send_message',
    r'rewardXP\(.*\)': 'content::Services::api_reward_xp',
    r'player\.getSkills\(\)\.addExperience\(.*\)': 'content::Services::add_experience',
    r'(getStatLevel|getDynLevel)\(.*\)': 'content::Services::api_get_stat_level / api_get_dyn_level',
    r'RandomFunction\.roll\(.*\)': 'content::everyday::roll',
    r'openNpcShop\(.*\)': 'content::Services::api_open_npc_shop',
}
LIBRARY_RECEIVERS = {'ChatAnim', 'FacialExpression', 'Topic', 'IfTopic', 'DialogueOption', 'super', 'this'}


def kebab(name):
    return re.sub(r'(?<=[a-z0-9])(?=[A-Z])', '-', name).lower()


def snake(name):
    return kebab(name).replace('-', '_')


# Folders directly under a kingdom (content/region/<kingdom>/<folder>) that group by role, not place: their content
# belongs to the kingdom, not to an area named "dialogue" or "quest" that every kingdom's wave would share.
KINGDOM_ROLE_FOLDERS = {'dialogue', 'diary', 'handlers', 'quest'}


def area_of(relative):
    """The world/content folder of a source: its place. content/region/<kingdom>/<place>/... is the place
    (region/misthalin/lumbridge/dialogue/X: lumbridge); content/region/<kingdom>/<role folder>/... the kingdom
    (region/asgarnia/dialogue/X: asgarnia); content/<top>/... outside region the top folder (global/dialogue/X:
    global). Anything else stops the scaffold: pass --area."""
    parts = pathlib.PurePosixPath(relative).parts
    if parts[:2] == ('content', 'region') and len(parts) > 4:
        return parts[2] if parts[3] in KINGDOM_ROLE_FOLDERS else parts[3]
    if parts[:1] == ('content',) and len(parts) > 2 and parts[1] != 'region':
        return parts[1]
    raise SystemExit(f'cannot tell the area of {relative} (expected content/region/<kingdom>/<place or role>/... or '
                     'content/<folder>/...): pass --area')


def blank(text):
    """The text with every comment and string or char literal replaced by spaces (newlines kept), so offsets and
    lines stay where they were and no bracket or keyword inside one is read as code."""
    def spaces(m):
        return re.sub(r'[^\n]', ' ', m.group(0))
    return re.sub(r'(?s)/\*.*?\*/|//[^\n]*|"""[\s\S]*?"""|"(?:\\.|[^"\\\n])*"|\'(?:\\.|[^\'\\\n])+\'', spaces, text)


def depth_at(code, offset):
    """The brace depth at `offset` of blanked code."""
    return code.count('{', 0, offset) - code.count('}', 0, offset)


# A class declaration: annotations and modifiers, the name, a Kotlin primary constructor, then the superclass, which
# may be qualified (`: core.game.dialogue.DialoguePlugin(player)`); its simple name is kept.
CLASS = re.compile(r'(?:@\w+(?:\([^)]*\))?\s+)*'
                   r'(?:(?:public|private|internal|protected|open|final|abstract|sealed|data|inner|static|enum|annotation|value)\s+)*'
                   r'class\s+(\w+)\s*(?:<[^>{]*>\s*)?(?:(?:@\w+\s+)*(?:public|private|internal|protected)?\s*constructor\s*)?'
                   r'(?:\((?:[^()]|\([^()]*\))*\))?\s*(?:(:|extends)\s*((?:[a-z_]\w*\s*\.\s*)*[A-Z]\w*))?')


def classes(text):
    """(name, superclass) of each top-level class the source declares, indented or not; the superclass is its simple
    name (None when it has none). A top-level `class` keyword this cannot read is an error, not a guess: the scaffold
    would otherwise write stubs for the wrong class."""
    code = blank(text)
    out = []
    for m in re.finditer(r'\bclass\b', code):
        if depth_at(code, m.start()) != 0 or re.search(r'(::|\.)\s*$', code[:m.start()]):
            continue  # nested, or `Foo::class` / `x.class`
        start = code.rfind('\n', 0, m.start()) + 1
        line = code[start:]
        found = CLASS.match(code, start + len(line) - len(line.lstrip(' \t')))
        # Without a superclass read, the header must end there (its body, the line's end, or the interfaces a Java
        # class implements): anything else (`<T : Comparable<T>>`, constructor parentheses nested deeper than the
        # pattern reads) is a header this did not read, not a class without a superclass.
        rest = code[found.end():].lstrip(' \t') if found else ''
        ended = found and re.search(r'\n[ \t]*$', found.group(0))  # the pattern's whitespace ran past the line's end
        unread = found and not found.group(3) and not ended and not re.match(r'(?:\{|\n|;|$|implements\b|where\b)', rest)
        if not found or found.start(1) < m.start() or unread:
            end = code.find('\n', m.start())
            raise SystemExit(f'cannot read the class declaration at line {code.count(chr(10), 0, m.start()) + 1}: '
                             f'{text[start:end if end >= 0 else len(text)].strip()!r}')
        superclass = re.sub(r'\s+', '', found.group(3)).rsplit('.', 1)[-1] if found.group(3) else None
        out.append((found.group(1), superclass))
    return out


def balanced(text, start):
    """The text from `start` (an opening bracket) to its matching closing bracket, inclusive."""
    depth = 0
    for i in range(start, len(text)):
        depth += 1 if text[i] in '({[' else -1 if text[i] in ')}]' else 0
        if depth == 0:
            return text[start:i + 1]
    return text[start:]


def ids_of(text):
    """getIds' NPC ids: (constant name, value) for NPCs.X_123, ('', value) for literals.

    Both forms: a block body (`getIds(): IntArray { return intArrayOf(...) }`, Java's `int[] getIds() {...}`) and an
    expression body (`getIds(): IntArray = intArrayOf(...)`)."""
    head = re.search(r'getIds\s*\(\s*\)[^{=;]*([{=])', text)
    if not head:
        return []
    if head.group(1) == '{':
        body = balanced(text, head.end(1) - 1)
    else:
        call = re.compile(r'\s*[\w.]*\s*\(').match(text, head.end(1))
        body = balanced(text, call.end() - 1) if call else text[head.end(1):text.find('\n', head.end(1))]
    out = [(m.group(1), int(m.group(2))) for m in re.finditer(r'NPCs\.([A-Z0-9_]+?_(\d+))\b', body)]
    return out or [('', int(v)) for v in re.findall(r'\b(\d{2,5})\b', body)]


# Reads the dialogue host already answers (the dialogue-dsl Player/NPC stand-ins record them): reported, not services.
HOST_READS = {'id', 'getId', 'name', 'getName', 'username', 'getUsername', 'isMale', 'male'}


def outside_calls(text, local, skipped=None):
    """Calls and property reads that look like they leave the dialogue library: candidates for Host services.

    A heuristic over the text, not a parse: calls through a local variable, an implicit `it`, an extension receiver
    or a value returned by another call are missed, and a library member it does not know is reported. `skipped`
    (a list) receives the player/npc reads the dialogue host already answers."""
    code = re.sub(r'"(?:\\.|[^"\\])*"', '""', text)
    code = re.sub(r'(?s)/\*.*?\*/|//[^\n]*', '', code)
    code = re.sub(r'(?m)^\s*(?:package|import)\s.*$', '', code)
    # A fully qualified name is its simple name (`core.game.dialogue.FacialExpression.HAPPY`, `core.ServerConstants`).
    code = re.sub(r'(?<![\w.])(?:core|content|org|java|javax|kotlin)\s*\.\s*(?:[a-z_]\w*\s*\.\s*)*(?=[A-Z])', '', code)
    # The arguments `open` receives (`vararg args: Any?`, `Object... args`): `args.size` reads them, not a service.
    local = set(local) | set(re.findall(r'\bvararg\s+(\w+)', code)) | set(re.findall(r'\.\.\.\s*(\w+)', code))
    found = {}
    # Receiver-qualified: GameWorld.settings?.name, player.questRepository.getStage(...)
    for m in re.finditer(r'(?<![\w.])([A-Za-z_]\w*)((?:\s*[?!]*\.\s*[A-Za-z_]\w*(?:\([^()]*\))?)+)', code):
        receiver, chain = m.group(1), re.sub(r'\s+', '', m.group(2))
        if receiver in CONSTANT_OBJECTS or receiver in local or receiver in KOTLIN_WORDS or receiver in LIBRARY_RECEIVERS:
            continue
        first = re.match(r'[?!]*\.(\w+)', chain).group(1)
        if receiver in ('player', 'npc') and first in HOST_READS:
            if skipped is not None and receiver + chain not in skipped:
                skipped.append(receiver + chain)
            continue
        if receiver in ('player', 'npc', 'interpreter') and first in DIALOGUE_VOCABULARY:
            continue
        found.setdefault(receiver + chain, None)
    # Unqualified calls of functions outside the vocabulary (ContentAPI and friends).
    # Functions the source declares itself (override fun addConversation()) are not calls out.
    declared = set(re.findall(r'\b(?:fun|void|boolean|int|Object|Component)\s+(\w+)\s*\(', code))
    for m in re.finditer(r'(?<![\w.])([a-z]\w*)\s*\(', code):
        name = m.group(1)
        if name not in DIALOGUE_VOCABULARY and name not in KOTLIN_WORDS and name not in local and name not in declared:
            found.setdefault(name + '(...)', None)
    return list(found)


def method_names(calls):
    names, out = set(), []
    for call in calls:
        words = re.findall(r'[A-Z]?[a-z0-9]+|[A-Z]+(?![a-z])', call.split('(')[0])
        name = '_'.join(w.lower() for w in words) or 'service'
        while name in names:
            name += '_'
        names.add(name)
        out.append(name)
    return out


def write(path, text, force, written):
    path = ROOT / path
    if path.exists() and not force:
        sys.exit(f'{path.relative_to(ROOT)} exists (pass --force to overwrite)')
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding='utf-8', newline='\n')
    written.append(path.relative_to(ROOT).as_posix())


def insert(path, marker, line, written):
    """Puts `line` before the marker line, once, at the marker's indentation."""
    path = ROOT / path
    text = path.read_text(encoding='utf-8')
    if re.sub(r'\s', '', line) in re.sub(r'\s', '', text):  # already there, perhaps reformatted
        return
    lines = text.split('\n')
    at = next((i for i, l in enumerate(lines) if l.strip() == marker), None)
    if at is None:
        sys.exit(f'{path.relative_to(ROOT)} has no "{marker}" line')
    lines.insert(at, re.match(r'\s*', lines[at]).group(0) + line)
    path.write_text('\n'.join(lines), encoding='utf-8', newline='\n')
    written.append(path.relative_to(ROOT).as_posix() + ' (registered)')


def add_mod(path, name, written, public=True):
    """Adds `pub mod name;` (or `mod name;`) after a mod.rs's last module line; rustfmt sorts the run, so parallel
    ports each add one line at a different place."""
    path = ROOT / path
    line = f'{"pub " if public else ""}mod {name};'
    lines = path.read_text(encoding='utf-8').split('\n')
    if line in (l.strip() for l in lines):
        return
    mods = [i for i, l in enumerate(lines) if re.match(r'(pub )?mod \w+;', l.strip())]
    at = mods[-1] + 1 if mods else next(i for i, l in enumerate(lines) if not l.startswith('//!'))
    lines.insert(at, line)
    path.write_text('\n'.join(lines), encoding='utf-8', newline='\n')
    written.append(path.relative_to(ROOT).as_posix() + ' (registered)')


def spawn_of(npc):
    """The NPC's first start-up spawn [x, y, plane] in the template's npc_spawns.json, if it is there."""
    import json
    spawns = ROOT / 'runs/startup-loaders-oracle/template/data/configs/npc_spawns.json'
    if not spawns.is_file():
        return None
    for row in json.loads(spawns.read_text(encoding='utf-8')):
        if row['npc_id'] == str(npc):
            m = re.search(r'\{(-?\d+),(-?\d+),(-?\d+),', row['loc_data'])
            return [int(m[1]), int(m[2]), int(m[3])] if m else None
    return None


def scenario_template(module, ids):
    npc = ids[0][1] if ids else 'TODO'
    at = spawn_of(npc) if ids else None
    name = module.replace('_dialogue', '').replace('_', '')[:12]
    return (f"crates/server/tests/live_dialogues/{name}.toml (a template; the format is in that folder's README.md):\n\n"
            f"npc = {npc}\n"
            f"at = {at if at else '[TODO, TODO, 0]'}  # its start-up spawn: stand a tile or two away\n"
            "items = 0\n\n"
            "[[step]]\n"
            'press = "talk"\n'
            'expect = "TODO: the first line said"\n'
            "chatbox = 241\n")


def rust_str(s):
    return s.replace('\\', '\\\\').replace('"', '\\"')


def const_name(name, value):
    return re.sub(r'_\d+$', '', name) if name else f'NPC_{value}'


def split_shared(calls):
    """(calls left for the port's Host, [(call, Services method)] already shared)."""
    left, shared = [], []
    for call in calls:
        service = next((s for pattern, s in SHARED_SERVICES.items() if re.fullmatch(pattern, call)), None)
        (shared.append((call, service)) if service else left.append(call))
    return left, shared


def native_module(relative, topic, plugin_classes, file_classes, ids, calls, shared, prefix):
    class_list = ', '.join(f'`{n}`' for n, _ in plugin_classes + file_classes)
    out = [f'//! {class_list} ({relative}).',
           '//! TODO: one sentence on what the content does.',
           '//!',
           f'//! Checked against fixtures/{topic} (oracle/{topic}); docs/{topic}.md has',
           '//! the scope and the services. Every call outside the dialogue library is',
           '//! a required [`Host`] or [`content::Services`] service with no default.',
           '//!',
           '//! Scaffold output: the bodies are stubs ("not ported yet") and the `Host`',
           '//! list is a text heuristic (it misses calls through locals, `it`, extension',
           '//! receivers and call results). The class enters the live world only',
           '//! through its `PORT` (`live: true`), set by hand once it is ported.',
           '#![allow(unused_imports)] // the scaffold imports what a port usually needs: trim it',
           'use crate::world::{',
           '    content,',
           '    dialogue::{self as d, Arg, NodeHandle, Plugin, PluginBody, Result, Text},',
           '    dialogue_dsl::{',
           '        ChatAnim, Dialogue, api,',
           '        labeller::{self, Conversation, DialogueOption, Dsl},',
           '        texts,',
           '    },',
           '};',
           '']
    for name, value in ids:
        out += [f'/// `NPCs.{name}`.' if name else '/// An NPC id of getIds.', f'pub const {const_name(name, value)}: i32 = {value};']
    out += ['']
    if calls:
        out += [f'/// The calls {pathlib.PurePosixPath(relative).name} makes outside the dialogue library, as the',
                '/// scaffold found them: give each its original signature, move one that other',
                '/// content shares to [`content::Services`], delete what is not a service (and',
                '/// this trait, its oracle/content-kit/hosts.rs block and live/ported file with',
                '/// it, once nothing is left).',
                'pub trait Host: content::Services {']
        for call, name in zip(calls, method_names(calls)):
            out += [f'    /// `{call}`.', f'    fn {name}(&mut self) -> Result<()>;']
        out += ['}', '']
    for call, service in shared:
        out += [f'// `{call}` is already a shared service: `{service}`.']
    if shared:
        out += ['']
    const_ids = ', '.join(const_name(n, v) for n, v in ids)
    for name, _ in plugin_classes:
        out += ["/// This module's entry in the content registry (crates/server/build.rs).",
                'pub const PORT: content::Port = content::Port {',
                f'    class: "{prefix}{name}",',
                f'    topic: "{topic}",',
                '    live: false,',
                '};', '']
        out += [f'/// `{name}`, the registered prototype (ClassScanner: `{name}()`, then `init()`).',
                'pub fn prototype<H: content::Host>() -> Plugin<H> {',
                f'    Plugin::prototype({name})',
                '}', '',
                f'/// `{name}`.',
                f'pub struct {name};',
                f'impl<H: content::Host> PluginBody<H> for {name} {{',
                '    fn class_name(&self) -> &str {',
                f'        "{name}"',
                '    }',
                '    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {',
                f'        Ok(vec![{const_ids}])',
                '    }',
                '    fn new_instance(',
                '        &self,',
                '        host: &mut H,',
                '        _: &Plugin<H>,',
                '        player: Option<NodeHandle>,',
                '    ) -> Result<Option<Plugin<H>>> {',
                f'        Plugin::new(host, player, {name}).map(Some)',
                '    }',
                '    fn handle(',
                '        &self,',
                '        _host: &mut H,',
                '        _this: &Plugin<H>,',
                '        _interface_id: i32,',
                '        _button_id: i32,',
                '    ) -> Result<bool> {',
                f'        // TODO: {name}.handle.',
                f'        Err(d::Error::Binding("{name}.handle is not ported yet".into()))',
                '    }',
                '    fn as_any(&self) -> &dyn std::any::Any {',
                '        self',
                '    }',
                '}', '']
    for name, _ in file_classes:
        out += [f'/// `{name}`.',
                f'pub struct {name};',
                f'impl<H: content::Host> Conversation<H> for {name} {{',
                '    fn class_name(&self) -> &str {',
                f'        "{name}"',
                '    }',
                "    fn add_conversation(&self, _host: &mut H, _c: &Dsl<'_, H>) -> Result<()> {",
                f'        // TODO: {name}.addConversation.',
                f'        Err(d::Error::Binding("{name}.addConversation is not ported yet".into()))',
                '    }',
                '}', '']
    return '\n'.join(out)


def generate_py(relative, topic, found):
    names = ', '.join(n for n, _ in found)
    return f'''"""Run the original {names} ({relative}) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/{topic}-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('{snake(topic)}_cases', HERE / 'cases.py')

SOURCES = ['{relative}']
SCOPE = (
    '{relative} compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). TODO: what the cases cover and what they do not. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('{topic}', SOURCES, cases, SCOPE, __doc__)
'''


def cases_py(topic, plugin_classes, ids, prefix):
    plugin = plugin_classes[0][0] if plugin_classes else None
    npc = ids[0][1] if ids else 0
    lines = [f'"""Cases for {topic}: what the original does, recorded by oracle/{topic}/generate.py.', '',
             '`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see',
             "oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)",
             'and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),',
             '`openArgs` (key, args: open(id, args...); true/false, ints, strings, null, {"npc": i}, {"item": [id, n]}),',
             '`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other',
             'dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.',
             '"""', '']
    if plugin:
        lines.append(f"CLASS = '{prefix}{plugin}'")
    lines += [f'NPC = {npc}', '',
              '# Recorded call names the corpus must reach (the generator fails without them).', 'NEEDED_EVENTS = []', '', '',
              'def cases():', '    yield from ()']
    if plugin:
        lines += ['    # A first case to adapt: register, talk to the NPC, then Continue on the chatbox.',
                  "    # talk = [dict(op='register', **{'class': CLASS}), dict(op='openId', key=NPC, npc=0)]",
                  "    # yield dict(name='talk', npcs=[NPC], actions=talk + [dict(op='handle', c=241, b=5)]), 1"]
    return '\n'.join(lines) + '\n'


def recording_host(module, area, calls):
    """The block appended to oracle/content-kit/hosts.rs: the recording host's answers to the port's services."""
    lines = [f'impl content::{area}::{module}::Host for Model {{']
    for call, name in zip(calls, method_names(calls)):
        lines += [f'    /// `{call}`.', f'    fn {name}(&mut self) -> Result<()> {{', f'        self.emit("{rust_str(call)}", vec![])', '    }']
    return '\n'.join(lines + ['}', ''])


def live_rs(module, area, calls, relative):
    out = [f"//! The live world's answers to `world::content::{area}::{module}::Host`",
           f'//! ({relative}). An answer that needs a system without a port refuses',
           '//! (and is listed in docs/live-world.md); none fabricates a success.',
           'use super::super::host::Live;',
           (f'use crate::world::{{content::{area}::{module}, dialogue::{{Error, Result}}}};' if calls
            else f'use crate::world::content::{area}::{module};'),
           '',
           f'impl {module}::Host for Live {{']
    for call, name in zip(calls, method_names(calls)):
        out += [f'    fn {name}(&mut self) -> Result<()> {{',
                f'        Err(Error::Binding("{rust_str(call)} is not answered in the live world yet".into()))',
                '    }']
    return '\n'.join(out + ['}', ''])


def doc_md(topic, relative, found, calls, kind, area):
    names = ', '.join(f'`{n}`' for n, _ in found)
    services = '\n'.join(f'- `{c}`: TODO (a service, a library call, or not a call)' for c in calls) or '- none found'
    return f'''# {names}

The original {names} (`{relative}`), ported to `world::content` and checked against its own JVM corpus
(`oracle/{topic}`, `fixtures/{topic}`). Laid out by `tools/content_scaffold.py {kind}`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask {topic}-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/{topic}`; `cargo test -p rs09-server --test all suite::content_dialogues::{area}::{snake(topic)}`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

{services}

## Not covered

TODO: what the corpus and the live binding do not establish.
'''


def rustfmt(written):
    """Formats the Rust files written or registered in, so a fresh scaffold passes `cargo fmt --check`."""
    paths = sorted({str(ROOT / w.split(' ')[0]) for w in written if w.split(' ')[0].endswith('.rs')})
    try:
        subprocess.run(['rustfmt', '--edition', '2024', *paths], cwd=ROOT, check=True)
    except (OSError, subprocess.CalledProcessError) as error:
        print(f'rustfmt did not run ({error}): run cargo fmt')


# Calls that change a quest's state: `getQuest(Quests.X)` followed by `start`, `finish` or `setStage`, the
# ContentAPI writers, and `questRepository.setStage(Quests.X, ...)`. Reads (`getQuest(...).getStage`,
# `getQuestStage`, `isQuestComplete`, `questRepository.getStage`) are not drivers.
QUEST_DRIVERS = (r'getQuest\(\s*Quests\.\w+\s*\)[?!]*\.(start|finish|setStage)\(|setQuestStage\(|startQuest\(|'
                 r'finishQuest\(|questRepository\??\.setStage\(\s*Quests\.')


def quest_row(name):
    """The registered quest class named `name` (a simple name, a class name, or its source path), parsed by
    tools/port_quests.py's `registered()` (ClassScanner's QUEST classes of the class scan, their Quest(...) calls)."""
    import importlib.util
    spec = importlib.util.spec_from_file_location('port_quests', ROOT / 'tools/port_quests.py')
    port_quests = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(port_quests)
    rows = port_quests.registered()
    wanted = pathlib.PurePosixPath(name.replace('\\', '/'))
    simple = wanted.stem if wanted.suffix in ('.kt', '.java') else name.split('.')[-1]
    matches = [r for r in rows if r['cls'].split('.')[-1] == simple]
    if len(matches) != 1:
        sys.exit(f'{name}: {len(matches)} registered quest classes named {simple} (the class scan registers '
                 f'{len(rows)}; a quest the scan does not register is not a quest port)')
    return matches[0]


def quest_readers(constant, quest_path):
    """Every pinned source outside the quest class that names Quests.<constant>: (relative, classes, the scanned
    classes among them, the lines naming it, the other Quests constants it reads)."""
    scan = (ROOT / 'crates/server/src/startup/scan_order.txt').read_text(encoding='utf-8')
    initializable = set(scan.split('[scan.initializable]\n', 1)[1].split('\n[', 1)[0].split())
    token = re.compile(r'\bQuests\.' + re.escape(constant) + r'\b')
    found = []
    for path in sorted(list(SERVER.rglob('*.kt')) + list(SERVER.rglob('*.java'))):
        relative = path.relative_to(SERVER).as_posix()
        if relative in (quest_path, 'content/data/Quests.kt'):
            continue
        text = path.read_text(encoding='utf-8')
        if not token.search(text):
            continue
        lines = [l.strip() for l in text.split('\n') if token.search(l)]
        package = re.search(r'(?m)^\s*package\s+([\w.]+)', text)
        prefix = package.group(1) + '.' if package else ''
        declared = classes(text)
        scanned = [n for n, _ in declared if prefix + n in initializable]
        others = sorted(set(re.findall(r'\bQuests\.([A-Z0-9_]+)\b', text)) - {constant})
        found.append((relative, declared, scanned, lines, others))
    return found


def quest_generate_py(topic, quest_path, dialogues, constant):
    # The dialogue first: a port's area is read from its first source (tools/test_content_scaffold.py).
    sources = dialogues + [quest_path, 'content/data/Quests.kt', 'core/game/node/entity/player/link/quest/Quest.java',
                           'core/game/node/entity/player/link/quest/QuestRepository.java',
                           'core/game/requirement/Requirement.kt']
    listed = ''.join(f"    '{s}',\n" for s in sources)
    return f'''"""Run the original {constant} quest (its Quest class and the dialogues that read its stage) on JDK 11 over the
dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins), and
record what it does. Laid out by tools/content_scaffold.py's quest kind (docs/quest-kit.md).

The original Quest, QuestRepository, Quests and Requirement.kt are listed among the sources, so they replace the
dialogue-dsl stand-ins of the same paths. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/{topic}-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('{snake(topic)}_cases', HERE / 'cases.py')

SOURCES = [
{listed}]
SCOPE = (
    'TODO: the sources compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content '
    'kit with the quest kit overlay; what the cases cover and what they do not (oracle/cooks-assistant/generate.py '
    'is the model).'
)

if __name__ == '__main__':
    kit.main('{topic}', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
'''


def quest_cases_py(topic, row, quest_class, dialogue_classes, ids, others):
    defs = ''.join(f"#   ['{o}', index, button, points, configs...],  # TODO: its Quest(...) values\n" for o in others)
    first = dialogue_classes[0] if dialogue_classes else 'TODO'
    npc = ids[0][1] if ids else 0
    return f'''"""Cases for {topic}: what the original {row['quest']} quest does, recorded by oracle/{topic}/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world plus the quest kit's `questClasses` (registered
through ClassScanner's QUEST branch), `questDefinitions` (other registered quests the classes read, by their
constructor values) and `questStages` (the saved stage of each quest index). oracle/cooks-assistant/cases.py is the
model.
"""

QUEST = '{quest_class}'
CLASS = '{first}'
NPC = {npc}
INDEX = {row['index']}
# The other quests the classes read, for `questDefinitions`:
{defs}

def case(name, actions, sweep=None, stage=0, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questClasses'] = [QUEST]
    out['questDefinitions'] = []
    out['questStages'] = {{str(INDEX): stage}}
    return out, sweep


def cases():
    yield from ()  # TODO: designed cases at every stage band (--check and the replay refuse an empty corpus)
'''


def quest_scenario_stub(module, row, npc, at):
    return (f'# A live_world quest scenario (tests/live_quests/README.md). TODO: walk every stage as a player does.\n'
            f'quest = "{row["quest"]}"\n'
            f'npc = {npc}\n'
            f'at = {at if at else "[0, 0, 0]  # TODO: near the NPC"}\n'
            f'character = "{module.replace("_", "")[:12]}"\n\n'
            '[[step]]\n'
            'stage = 0\n')


def quest_main(args):
    """`quest <QuestClass>`: lays out a quest port (docs/quest-kit.md, section 1)."""
    row = quest_row(args.source)
    quest_class = row['cls']
    quest_path = next((quest_class.replace('.', '/') + ext for ext in ('.kt', '.java')
                       if (SERVER / (quest_class.replace('.', '/') + ext)).is_file()), None)
    if quest_path is None:
        sys.exit(f'{quest_class}: no source under {SERVER.relative_to(ROOT)}')
    constant = row['quest']
    topic = args.topic or kebab(quest_class.split('.')[-1])
    module = snake(topic)
    print(f'{quest_class}: Quest(Quests.{constant}, index {row["index"]}, button {row["button"]}, points '
          f'{row["points"]}, configs {row["configs"]}); overrides {row["overrides"] or "none"}')
    print(f'\nThe sources that name Quests.{constant}:')
    dialogues, listeners, readers, files, others = [], [], [], [], set()
    for relative, declared, scanned, lines, other in quest_readers(constant, quest_path):
        kinds = ', '.join(f'{n} ({s or "no superclass"}{", scanned" if n in scanned else ""})' for n, s in declared)
        print(f'  {relative}: {kinds}')
        for line in lines:
            print(f'      {line}')
        plugin = [n for n, s in declared if s in ('DialoguePlugin', 'SimpleDialoguePlugin') and n in scanned]
        # A dialogue joins the quest's corpus when it changes the quest's state (QUEST_DRIVERS); a dialogue that only
        # reads it is its own port, answered by the registry.
        drives = any(re.search(QUEST_DRIVERS, l) for l in lines)
        if plugin and drives:
            dialogues.append((relative, plugin))
            others.update(other)
        elif plugin:
            readers.append(relative)
        elif drives and any(s in ('DialogueLabeller', 'DialogueFile', 'DialogueBuilderFile') for _, s in declared):
            files.append(relative)
        elif any(s in ('InteractionListener', 'InterfaceListener') for _, s in declared):
            listeners.append(relative)
    if others:
        print(f'\nOther quests the dialogues read (the live registry answers them as NotPorted objects; the corpus '
              f'registers them by their constructor values): {", ".join(sorted(others))}')
    if files:
        sys.exit('\nDialogue files drive the quest (' + ', '.join(files) + '): the quest kind lays out a scanned '
                 'DialoguePlugin that drives it, not a file reached from another dialogue; lay this port out by hand')
    if not dialogues:
        sys.exit(f'\nNo scanned DialoguePlugin drives Quests.{constant}: nothing for the quest kind to lay out')
    if len(dialogues) > 1:
        sys.exit(f'\n{len(dialogues)} scanned DialoguePlugins read the quest: the quest kind lays out one corpus with '
                 'one dialogue port so far; port the others with the dialogue kind and join them by hand')
    written = []
    ids, dialogue_classes = [], []
    if dialogues:
        relative, plugin = dialogues[0]
        text = (SERVER / relative).read_text(encoding='utf-8')
        found = classes(text)
        plugin_classes = [(n, s) for n, s in found if s in ('DialoguePlugin', 'SimpleDialoguePlugin')]
        file_classes = [(n, s) for n, s in found if s in ('DialogueLabeller', 'DialogueFile', 'DialogueBuilderFile')]
        package = re.search(r'(?m)^\s*package\s+([\w.]+)', text)
        prefix = package.group(1) + '.' if package else ''
        dialogue_classes = [prefix + n for n in plugin]
        dialogue_module = snake(kebab(plugin[0]))
        area = args.area or area_of(relative)
        calls, shared = split_shared(outside_calls(text, {n for n, _ in found}, []))
        ids = ids_of(text)
        write(f'crates/server/src/world/content/{area}/{dialogue_module}.rs',
              native_module(relative, topic, plugin_classes, file_classes, ids, calls, shared, prefix), args.force,
              written)
        add_mod(f'crates/server/src/world/content/{area}/mod.rs', dialogue_module, written)
        if calls:
            write(f'crates/server/src/world/live/ported/{dialogue_module}.rs',
                  live_rs(dialogue_module, area, calls, relative), args.force, written)
            add_mod('crates/server/src/world/live/ported/mod.rs', dialogue_module, written, public=False)
            insert('oracle/content-kit/hosts.rs', '// content-scaffold: recording hosts',
                   recording_host(dialogue_module, area, calls), written)
    write(f'oracle/{topic}/generate.py', quest_generate_py(topic, quest_path, [r for r, _ in dialogues], constant),
          args.force, written)
    write(f'oracle/{topic}/cases.py', quest_cases_py(topic, row, quest_class, dialogue_classes, ids, sorted(others)),
          args.force, written)
    write(f'oracle/ci.d/{topic}.toml',
          f'[[check]]\nname = "Reproduce original {constant} quest ({topic})"\nxtask = ["{topic}-oracle", "--check"]\n'
          'always = "runs through xtask\'s <topic>-oracle fallback arm, whose generator the input check cannot resolve"\n',
          args.force, written)
    npc = ids[0][1] if ids else 0
    write(f'crates/server/tests/live_quests/{module}.toml', quest_scenario_stub(module, row, npc, spawn_of(npc)),
          args.force, written)
    rustfmt(written)
    print('\nWrote:\n' + '\n'.join('  ' + w for w in written))
    if listeners:
        print('\nListeners that name the quest wait for the listener form (listener-kit); nothing is laid out for '
              'them:\n' + '\n'.join('  ' + l for l in listeners))
    content = ''.join(p.read_text(encoding='utf-8') for p in (ROOT / 'crates/server/src/world/content').rglob('*.rs'))
    if f'"{quest_class}"' not in content:
        print('\nThe quest class has no native port: write it as a quests::Quest (world/content/lumbridge/'
              'cooks_assistant.rs is the model) and add it to PORTED in world/live/quests.rs.')
    print(f'\nNext: fill oracle/{topic}/cases.py and SCOPE, run `cargo xtask {topic}-oracle` (then --check), port the '
          'dialogue stubs, answer its Host in oracle/content-kit/hosts.rs and live, run the replay, then walk the quest '
          f'in crates/server/tests/live_quests/{module}.toml (docs/quest-kit.md).')


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('kind', choices=['dialogue', 'generic', 'quest'])
    parser.add_argument('source', help='the original source, relative to reference/server/Server/src/main (or a full path)')
    parser.add_argument('--topic', help='oracle/fixtures folder name (default: the first class in kebab case)')
    parser.add_argument('--area', help="world/content folder (default: the source's place, see area_of)")
    parser.add_argument('--force', action='store_true', help='overwrite files the scaffold writes')
    parser.add_argument('--no-generate', action='store_true', help='do not run the generator for the empty corpus')
    parser.add_argument('--java-home', help='JDK for the generator (default: RS09_ORACLE_JAVA_HOME, then java on PATH)')
    args = parser.parse_args()
    if args.kind == 'quest':
        return quest_main(args)
    source = pathlib.Path(args.source)
    relative = source.resolve().relative_to(SERVER.resolve()).as_posix() if source.is_absolute() else source.as_posix()
    text = (SERVER / relative).read_text(encoding='utf-8')
    found = classes(text)
    if not found:
        sys.exit(f'no top-level class in {relative}')
    plugin_classes = [(n, s) for n, s in found if s in ('DialoguePlugin', 'SimpleDialoguePlugin')]
    file_classes = [(n, s) for n, s in found if s in ('DialogueLabeller', 'DialogueFile', 'DialogueBuilderFile')]
    if args.kind == 'dialogue' and not plugin_classes + file_classes:
        sys.exit(f'{relative} declares no dialogue class ({found}); use the generic kind')
    # Named after the dialogue class, not whichever class the file declares first (an enum or a helper class).
    topic = args.topic or kebab((plugin_classes + file_classes + found)[0][0])
    module = snake(topic)
    area = args.area or area_of(relative)
    skipped = []
    calls, shared = split_shared(outside_calls(text, {n for n, _ in found}, skipped))
    ids = ids_of(text)
    package = re.search(r'(?m)^\s*package\s+([\w.]+)', text)
    prefix = package.group(1) + '.' if package else ''
    written = []
    if len(plugin_classes) > 1:
        sys.exit(f'{relative} declares {len(plugin_classes)} DialoguePlugins: a module has one PORT; split it by hand')
    write(f'crates/server/src/world/content/{area}/{module}.rs',
          native_module(relative, topic, plugin_classes, file_classes, ids, calls, shared, prefix), args.force, written)
    if not (ROOT / f'crates/server/src/world/content/{area}/mod.rs').exists():
        write(f'crates/server/src/world/content/{area}/mod.rs',
              f'//! Ported content of `{pathlib.PurePosixPath(relative).parent.as_posix()}`.\n', False, written)
        add_mod('crates/server/src/world/content/mod.rs', area, written)
    add_mod(f'crates/server/src/world/content/{area}/mod.rs', module, written)
    write(f'docs/{topic}.md', doc_md(topic, relative, found, calls + [f'{c} (shared: {s})' for c, s in shared], args.kind, area),
          args.force, written)
    if args.kind == 'generic':
        rustfmt(written)
        print('Wrote:\n' + '\n'.join('  ' + w for w in written))
        print(f'\nThe generic kind has no shared oracle layer yet: write oracle/{topic}/ from the closest existing corpus '
              '(docs/content-porting.md, "Other content").')
        return
    if calls:
        # The port's own Host joins content::Host (generated): both hosts must answer it or the build fails (E0277).
        write(f'crates/server/src/world/live/ported/{module}.rs', live_rs(module, area, calls, relative), args.force, written)
        add_mod('crates/server/src/world/live/ported/mod.rs', module, written, public=False)
        insert('oracle/content-kit/hosts.rs', '// content-scaffold: recording hosts', recording_host(module, area, calls), written)
    write(f'oracle/{topic}/generate.py', generate_py(relative, topic, found), args.force, written)
    write(f'oracle/{topic}/cases.py', cases_py(topic, plugin_classes, ids, prefix), args.force, written)
    names = ', '.join(n for n, _ in found)
    # tools/run_oracles.py --check-inputs: the `<topic>-oracle` fallback arm has no generator it can resolve.
    write(f'oracle/ci.d/{topic}.toml',
          f'[[check]]\nname = "Reproduce original {names} content ({topic})"\nxtask = ["{topic}-oracle", "--check"]\n'
          'always = "runs through xtask\'s <topic>-oracle fallback arm, whose generator the input check cannot resolve"\n',
          args.force, written)
    rustfmt(written)
    print('Wrote:\n' + '\n'.join('  ' + w for w in written))
    print('\nOutside calls found (now Host methods; fix their signatures):\n' + ('\n'.join('  ' + c for c in calls) or '  none'))
    if shared:
        print('Already shared services:\n' + '\n'.join(f'  {c} -> {s}' for c, s in shared))
    if skipped:
        print('Not services (the dialogue host answers these player/npc reads):\n' + '\n'.join('  ' + c for c in skipped))
    if not args.no_generate:
        command = [sys.executable, str(ROOT / f'oracle/{topic}/generate.py')]
        if args.java_home:
            command += ['--java-home', args.java_home]
        print('\nGenerating the empty corpus: ' + ' '.join(command), flush=True)
        subprocess.run(command, cwd=ROOT, check=True)
    print(f'\nThe empty corpus is not a port yet: --check and the replay refuse a corpus without designed cases or '
          f'a scope with TODO in it.\nNext: fill oracle/{topic}/cases.py and SCOPE, run `cargo xtask {topic}-oracle` '
          f'(then --check), port the stubs in world/content/{area}/{module}.rs and run `cargo test -p rs09-server '
          f'--test all suite::content_dialogues::{area}::{module}`. Then set its PORT to live: true (docs/content-porting.md, '
          'step 6) and add a live_world scenario (step 7):\n')
    print(scenario_template(module, ids))


if __name__ == '__main__':
    main()
