#!/usr/bin/env python3
"""Lay out a listener content port: the listener form of the content scaffold (docs/content-porting.md, "The listener
kit").

    cargo xtask content-scaffold listener content/region/misthalin/lumbridge/handlers/FredChestListener.kt
    python tools/listener_scaffold.py <source> [--topic T] [--area A] [--force] [--no-generate] [--java-home JDK]

The source (relative to reference/server/Server/src/main) declares an `InteractionListener` class. The scaffold writes

- world/content/<area>/<module>.rs: the class name, `pub const LISTENER` (`live: false`), `listener()` and a
  `define_listeners` (and `define_destination_overrides` when the class overrides it) making the class's registrations
  in the source's order with the kit's calls (`l::on`, `l::on_ids`, `l::on_generic`, `l::on_use_with`,
  `l::set_dest_ids`, ...), each with its lambda's name (`defineListeners$1`, ...) and a handler stub that refuses
  ("... is not ported yet"); and its `pub mod` line;
- oracle/<topic>/generate.py and cases.py (no cases, a SCOPE that says TODO) over oracle/content-kit/listener.py;
- oracle/ci.d/<topic>.toml and docs/<topic>.md (a stub);

and runs the generator once (the source must compile unchanged over the listener kit). Nothing registers the port
anywhere else: crates/server/build.rs reads its `LISTENER` (the registry, the replay test
`suite::content_listeners::<area>::<module>` and, once `live: true`, the live registration).

The registration parser is a text heuristic over the `on`/`onUseWith`/`onUseAnyWith`/`onUseWithPlayer`/`onEquip`/
`onUnequip`/`setDest` calls of the class: ids written as constants (`NPCs.X_123`, a `val`/`const val` of the file) or
literals are resolved, anything else is left as a TODO in the generated call; a lambda that reads a property of the
class (it captures `this`) must be made `Handler::capturing` by hand (the corpus shows it: a second instance registers
new labels). Read the source, not just the output.

Every generated file is UTF-8 with LF line endings.
"""
import argparse
import importlib.util
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('content_scaffold', ROOT / 'tools/content_scaffold.py')
cs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cs)
SERVER = cs.SERVER

KINDS = {'ITEM': 'l::ITEM', 'SCENERY': 'l::SCENERY', 'NPC': 'l::NPC', 'GROUNDITEM': 'l::GROUND_ITEM', 'PLAYER': 'l::PLAYER'}
CALLS = ['onUseWithPlayer', 'onUseAnyWith', 'onUseWith', 'onUnequip', 'onEquip', 'setDest', 'on']


def split_args(inner):
    """Top-level comma-separated arguments of a call's parentheses (without them)."""
    out, depth, start, quoted = [], 0, 0, False
    for i, ch in enumerate(inner):
        if ch == '"' and (i == 0 or inner[i - 1] != '\\'):
            quoted = not quoted
        if quoted:
            continue
        if ch in '([{':
            depth += 1
        elif ch in ')]}':
            depth -= 1
        elif ch == ',' and depth == 0:
            out.append(inner[start:i].strip())
            start = i + 1
    if inner[start:].strip():
        out.append(inner[start:].strip())
    return out


def values(text):
    """`val`/`const val`/`private const val` NAME = EXPR of the file, by name."""
    pattern = r'(?m)^\s*(?:(?:private|internal|public)\s+)?(?:const\s+)?val\s+(\w+)\s*(?::\s*\w+)?\s*=\s*(.+)$'
    return {m.group(1): m.group(2).strip() for m in re.finditer(pattern, text)}


def resolve(expr, names, depth=0):
    """An id expression as an integer, or None."""
    expr = expr.strip()
    if re.fullmatch(r'-?\d+', expr):
        return int(expr)
    m = re.fullmatch(r'(?:org\.rs09\.consts\.)?\w+\.[A-Z0-9_]+?_(\d+)', expr)
    if m:
        return int(m.group(1))
    if expr in names and depth < 5:
        return resolve(names[expr], names, depth + 1)
    return None


def id_list(expr, names):
    """An id array expression (`intArrayOf(...)`, a name of one) as a Rust slice."""
    expr = expr.strip()
    if expr in names and resolve(expr, names) is None:
        expr = names[expr]
    m = re.fullmatch(r'intArrayOf\((.*)\)', expr, re.S)
    if m:
        items = [resolve(a, names) for a in split_args(m.group(1))]
        if all(i is not None for i in items):
            return '&[' + ', '.join(map(str, items)) + ']'
    return f'&[/* TODO: {cs.rust_str(expr)} */]'


def kind(expr):
    m = re.fullmatch(r'(?:IntType\.)?(ITEM|SCENERY|NPC|GROUNDITEM|PLAYER)', expr.strip())
    return KINDS[m.group(1)] if m else None


def strings(args):
    out = []
    for a in args:
        m = re.fullmatch(r'"((?:[^"\\]|\\.)*)"', a.strip())
        out.append(f'"{m.group(1)}"' if m else f'/* TODO: {cs.rust_str(a)} */ ""')
    return '&[' + ', '.join(out) + ']'


def ints(args, names):
    return ', '.join(str(resolve(a, names)) if resolve(a, names) is not None else f'/* TODO: {cs.rust_str(a)} */ 0'
                     for a in args)


def handler_kind(call):
    return {'setDest': 'Dest', 'onUseWith': 'Use', 'onUseAnyWith': 'Use', 'onUseWithPlayer': 'Use'}.get(call, 'On')


def rust_call(call, args, names, name, handler):
    h = f'{handler_kind(call)}::new("{name}", {handler}::<H>)'
    todo = f'/* TODO: {cs.rust_str(", ".join(args))} */'
    if call == 'on':
        if args and kind(args[0]):  # on(type, *options)
            return f'l::on_generic(host, CLASS, {kind(args[0])}, {strings(args[1:])}, {h})'
        if len(args) >= 2 and kind(args[1]):
            single = resolve(args[0], names)
            if single is not None:
                return f'l::on(host, CLASS, {single}, {kind(args[1])}, {strings(args[2:])}, {h})'
            return f'l::on_ids(host, CLASS, {id_list(args[0], names)}, {kind(args[1])}, {strings(args[2:])}, {h})'
    if call == 'onUseWith' and len(args) >= 2 and kind(args[0]):
        single = resolve(args[1], names)
        if single is not None:
            return f'l::on_use_with(host, CLASS, {kind(args[0])}, {single}, &[{ints(args[2:], names)}], {h})'
        return (f'l::on_use_with_ids(host, CLASS, {kind(args[0])}, {id_list(args[1], names)}, '
                f'&[{ints(args[2:], names)}], {h})')
    if call == 'onUseAnyWith' and args and kind(args[0]):
        return f'l::on_use_any_with(host, CLASS, {kind(args[0])}, &[{ints(args[1:], names)}], {h})'
    if call == 'onUseWithPlayer':
        return f'l::on_use_with_player(host, CLASS, &[{ints(args, names)}], {h})'
    if call in ('onEquip', 'onUnequip') and args:
        single = resolve(args[0], names)
        equip = 'true' if call == 'onEquip' else 'false'
        if single is not None:
            return f'l::on_equip(host, CLASS, {single}, {equip}, {h})'
        return f'l::on_equip(host, CLASS, 0, {equip}, {h}) {todo} /* onEquip(ids): one registration per id */'
    if call == 'setDest' and args and kind(args[0]):
        rest = args[1:]
        if rest and not rest[0].startswith('"'):
            single = resolve(rest[0], names)
            if single is not None and len(rest) == 1:
                return f'l::set_dest(host, CLASS, {kind(args[0])}, {single}, {h})'
            return f'l::set_dest_ids(host, CLASS, {kind(args[0])}, {id_list(rest[0], names)}, {strings(rest[1:])}, {h})'
        return f'l::set_dest_options(host, CLASS, {kind(args[0])}, {strings(rest)}, {h})'
    return f'l::on_generic(host, CLASS, l::NPC, &[], {h}) {todo}'


def registrations(body, names, method):
    """The registration calls of one method body, in order: (Rust call, handler kind, lambda name, handler, source)."""
    out, n, pos = [], 0, 0
    pattern = re.compile(r'(?<![\w.])(' + '|'.join(CALLS) + r')\s*\(')
    tag = '' if method == 'defineListeners' else 'dest_'
    while True:
        m = pattern.search(body, pos)
        if not m:
            break
        inner = cs.balanced(body, m.end() - 1)
        lam = re.compile(r'\s*\{').match(body, m.end() - 1 + len(inner))
        if not lam:
            pos = m.end()
            continue
        lambda_text = cs.balanced(body, lam.end() - 1)
        pos = lam.end() - 1 + len(lambda_text)
        n += 1
        name, handler = f'{method}${n}', f'handler_{tag}{n}'
        call = m.group(1)
        out.append((rust_call(call, split_args(inner[1:-1]), names, name, handler), handler_kind(call), name, handler,
                    lambda_text))
        # A lambda inside this one takes the next number in the original without being a registration.
        n += len(re.findall(r'\{\s*(?:\w+\s*,\s*)*\w+\s*->', lambda_text[1:]))
    return out


SIGNATURES = {
    'On': '(_host: &mut H, _player: &NodeHandle, _node: &Node<H>) -> Result<bool>',
    'Use': '(_host: &mut H, _player: &NodeHandle, _used: &Node<H>, _with: &Node<H>) -> Result<bool>',
    'Dest': '(_host: &mut H, _entity: &NodeHandle, _node: &Node<H>) -> Result<[i32; 3]>',
}


def native_module(relative, topic, name, package, found):
    defs, handlers = [], []
    for method, regs in found:
        lines = [f'/// `{method}()`.', f'fn {cs.snake(method)}<H: ListenerHost>(host: &mut H) -> Result<()> {{']
        lines += [f'    {call}?;' for call, _, _, _, _ in regs]
        lines += ['    Ok(())', '}']
        defs.append('\n'.join(lines))
        for _, hkind, lname, handler, text in regs:
            source = '\n'.join('/// ' + line.rstrip() for line in text.strip().split('\n')[:12])
            handlers.append(f'''/// The `{lname}` lambda: TODO port its body (the original below), then make it
/// `Handler::capturing` if it reads a property of the class.
///
/// ```kotlin
{source}
/// ```
fn {handler}<H: ListenerHost>{SIGNATURES[hkind]} {{
    Err(content::refused("{lname} of {name} is not ported yet"))
}}''')
    overrides = ('define_destination_overrides::<H>' if any(m == 'defineDestinationOverrides' for m, _ in found)
                 else 'l::no_overrides::<H>')
    return f'''//! {name} (`{relative}`), a listener port laid out by tools/listener_scaffold.py
//! (docs/content-porting.md, "The listener kit"). TODO: what the class does.
#![allow(unused_imports)]
use crate::world::{{
    content::{{
        self,
        listener::{{self as l, Dest, Listener, ListenerHost, Node, On, Use}},
    }},
    dialogue::{{NodeHandle, Result}},
}};

/// The scanned class name.
pub const CLASS: &str = "{package}{name}";

pub const LISTENER: l::Port = l::Port {{
    class: CLASS,
    topic: "{topic}",
    live: false,
}};

pub fn listener<H: ListenerHost>() -> Listener<H> {{
    Listener {{
        define_listeners: define_listeners::<H>,
        define_destination_overrides: {overrides},
    }}
}}

''' + '\n\n'.join(defs + handlers) + '\n'


def generate_py(relative, topic, name):
    return f'''"""Run the original {name} ({relative}) on JDK 11 over the listener kit (oracle/content-kit/listener.py) and
record what it does. Laid out by tools/listener_scaffold.py.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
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


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('{cs.snake(topic)}_cases', HERE / 'cases.py')

SOURCES = ['{relative}']
SCOPE = (
    'TODO: {relative} compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit; '
    'what the cases cover and what they do not.'
)

if __name__ == '__main__':
    kit.main('{topic}', SOURCES, cases, SCOPE, __doc__)
'''


def cases_py(topic, full_name, regs):
    notes = '\n'.join(f'    # {lname} ({hkind}): {call.split("(")[0]}' for call, hkind, lname, _, _ in regs) or '    #'
    return f'''"""Cases for {topic}: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, ...) plus the kit's (`shop`,
`settings`, ...) and the listener kit's (`scenery`: [id, x, y, z] per scenery node) and its `actions`: `define`
(class), `interact` (type, id, option, node), `use` (type, usedId, withId, used, with), `equip` (id, node, equip),
`dest` (type, id, option, node), and the dialogue kit's and dialogue-dsl's actions (oracle/content-kit/ListenerOps.java).
A node is ["npc", i], ["scenery", i], ["item", i] or ["player"]. `sweep` is the index of an action whose recorded calls
each fail once in turn, or None.
"""

CLASS = '{full_name}'

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = []

DEFINE = {{'op': 'define', 'class': CLASS}}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    return out, sweep


def cases():
    # TODO: the registration (sweep 0), then each handler on its node (sweep it), the options' case, an unregistered
    # option and node, firing before registration, a node of another kind, a second definition (a lambda that captures
    # the instance registers new labels). The registrations:
{notes}
    return
    yield
'''


def doc_md(topic, relative, name, area, module):
    return f'''# {name}

The original {name} (`{relative}`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/{topic}`, `fixtures/{topic}`). Laid out by `tools/listener_scaffold.py`.

## What is ported

TODO: the registrations, the handlers and what the live world does with them.

## The corpus

`cargo xtask {topic}-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit and reproduces `fixtures/{topic}`; `cargo test -p rs09-server --test all
suite::content_listeners::{area}::{module}` replays it natively. TODO: the cases and their counts.

## Services

TODO: each call outside the listener and dialogue libraries and what it became.

## Not covered

TODO: what the corpus and the live binding do not establish.

## Rules for changes

TODO: the quirks to keep.
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('source', help='the original source, relative to reference/server/Server/src/main (or a full path)')
    parser.add_argument('--topic', help='oracle/fixtures folder name (default: the class in kebab case)')
    parser.add_argument('--area', help="world/content folder (default: the source's region folder)")
    parser.add_argument('--force', action='store_true', help='overwrite files the scaffold writes')
    parser.add_argument('--no-generate', action='store_true', help='do not run the generator for the empty corpus')
    parser.add_argument('--java-home', help='JDK for the generator (default: RS09_ORACLE_JAVA_HOME, then java on PATH)')
    args = parser.parse_args()
    source = pathlib.Path(args.source)
    relative = source.resolve().relative_to(SERVER.resolve()).as_posix() if source.is_absolute() else source.as_posix()
    text = (SERVER / relative).read_text(encoding='utf-8')
    listeners = [n for n, s in cs.classes(text) if s == 'InteractionListener']
    if len(listeners) != 1:
        sys.exit(f'{relative} declares {len(listeners)} InteractionListener classes ({cs.classes(text)}): one per port')
    name = listeners[0]
    head = re.search(r'class\s+' + name + r'\b[^{]*\{', text)
    body = cs.balanced(text, head.end() - 1)
    names = values(text)
    found = []
    for method in ['defineListeners', 'defineDestinationOverrides']:
        m = re.search(r'override\s+fun\s+' + method + r'\s*\(\s*\)\s*(?::\s*Unit\s*)?\{', body)
        if m:
            found.append((method, registrations(cs.balanced(body, m.end() - 1), names, method)))
    if not found:
        sys.exit(f'{name} overrides neither defineListeners nor defineDestinationOverrides')
    topic = args.topic or cs.kebab(name)
    module = cs.snake(topic)
    area = args.area or cs.area_of(relative)
    package = re.search(r'(?m)^package\s+([\w.]+)', text)
    package = package.group(1) + '.' if package else ''
    written = []
    cs.write(f'crates/server/src/world/content/{area}/{module}.rs', native_module(relative, topic, name, package, found),
             args.force, written)
    if not (ROOT / f'crates/server/src/world/content/{area}/mod.rs').exists():
        cs.write(f'crates/server/src/world/content/{area}/mod.rs',
                 f'//! Ported content of `{pathlib.PurePosixPath(relative).parent.as_posix()}`.\n', False, written)
        cs.add_mod('crates/server/src/world/content/mod.rs', area, written)
    cs.add_mod(f'crates/server/src/world/content/{area}/mod.rs', module, written)
    regs = [r for _, rs in found for r in rs]
    cs.write(f'oracle/{topic}/generate.py', generate_py(relative, topic, name), args.force, written)
    cs.write(f'oracle/{topic}/cases.py', cases_py(topic, package + name, regs), args.force, written)
    cs.write(f'oracle/ci.d/{topic}.toml',
             f'[[check]]\nname = "Reproduce original {name} content ({topic})"\nxtask = ["{topic}-oracle", "--check"]\n'
             'always = "runs through xtask\'s <topic>-oracle fallback arm, whose generator the input check cannot resolve"\n',
             args.force, written)
    cs.write(f'docs/{topic}.md', doc_md(topic, relative, name, area, module), args.force, written)
    cs.rustfmt(written)
    print('Wrote:\n' + '\n'.join('  ' + w for w in written))
    print("\nRegistrations found (in the source's order):")
    for call, hkind, lname, _, _ in regs:
        print(f'  {lname} ({hkind}): {call}')
    todo = sum('TODO' in r[0] for r in regs)
    if todo:
        print(f'{todo} registration(s) have a TODO: resolve them by hand.')
    if not args.no_generate:
        command = [sys.executable, str(ROOT / f'oracle/{topic}/generate.py')]
        if args.java_home:
            command += ['--java-home', args.java_home]
        print('\nGenerating the empty corpus: ' + ' '.join(command), flush=True)
        subprocess.run(command, cwd=ROOT, check=True)
    print(f'\nThe empty corpus is not a port yet: --check and the replay refuse a corpus without designed cases or a '
          f'scope with TODO in it.\nNext: fill oracle/{topic}/cases.py and SCOPE, run `cargo xtask {topic}-oracle` '
          f'(then --check), port the handlers in world/content/{area}/{module}.rs and run `cargo test -p rs09-server '
          f'--test all suite::content_listeners::{area}::{module}`. Then set its LISTENER to live: true and add '
          "crates/server/tests/live_listeners/<name>.toml (the format is in that folder's README.md).")


if __name__ == '__main__':
    main()
