"""Generate crates/server/src/world/quests/table.rs from the pinned server sources.

Read, never changed: content/data/Quests.kt (the enum, in declaration order), the
quest classes of the start-up's class scan (crates/server/src/startup/scan_order.txt,
`[scan.initializable]`, in that order) with their constructor values and the Quest
members each overrides, core/game/requirement/Requirement.kt (QuestRequirements with
its requirement lists) and QuestTabUtils.getNameForButton.

Constructor values are data the class passes to Quest's constructor; the generator
resolves the few named constants they use from the class's own package, or from the
ConstLib values listed in CONSTLIB below (the quests oracle checks those against the
pinned jar). `--check` regenerates in memory and fails if the file differs.
"""
import argparse
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
SERVER = ROOT / 'reference/server/Server/src/main'
SCAN = ROOT / 'crates/server/src/startup/scan_order.txt'
TARGET = ROOT / 'crates/server/src/world/quests/table.rs'

# org.rs09.consts.Vars values named by quest constructors (ConstLib 1.4.28; the
# quests oracle compares them with the jar through javap).
CONSTLIB = {'Vars.VARP_QUEST_CHOMPY': 293}

# The Quest members a class can override, as the framework dispatches them.
MEMBERS = ['start', 'drawJournal', 'finish', 'reset', 'questCloseEvent', 'getConfig', 'updateVarps',
           'hasRequirements', 'setStage', 'isStarted', 'isCompleted', 'getStage', 'line', 'limitScrolling',
           'drawReward', 'fireEvent', 'toString']


def read(path):
    return path.read_text(encoding='utf-8').replace('\r\n', '\n')


def quests_enum():
    text = read(SERVER / 'content/data/Quests.kt')
    body = text[text.index('enum class Quests'):]
    body = body[body.index('{') + 1:body.index(';')]
    rows = re.findall(r'([A-Z0-9_]+)\("((?:[^"\\]|\\.)*)"\)', body)
    if len(rows) != body.count('("'):
        raise RuntimeError('Quests.kt: an entry was not understood')
    return [(name, value.replace('\\"', '"')) for name, value in rows]


def class_source(name):
    """The source declaring class `name`: the file at its package's path, or else a file of the class's simple name
    whose `package` line names its package (FremennikTrials.kt declares `core.game.content.quest.fremtrials` from
    content/region/fremennik/rellekka/quest/thefremenniktrials/, and the class scan registers it under that name)."""
    base = name.split('$')[0].replace('.', '/')
    for ext in ('.kt', '.java'):
        path = SERVER / (base + ext)
        if path.exists():
            return path
    package, _, simple = name.split('$')[0].rpartition('.')
    for ext in ('.kt', '.java'):
        for path in sorted(SERVER.rglob(simple + ext)):
            declared = re.search(r'^\s*package\s+([\w.]+)', read(path), re.M)
            if declared and declared.group(1) == package:
                return path
    return None


def strip_comments(text):
    text = re.sub(r'/\*.*?\*/', '', text, flags=re.S)
    return re.sub(r'//[^\n]*', '', text)


def constant(token, text, folder):
    token = token.strip()
    if re.fullmatch(r'-?\d+', token):
        return int(token)
    if token in CONSTLIB:
        return CONSTLIB[token]
    pattern = r'(?:const\s+val|static\s+final\s+int)\s+' + re.escape(token) + r'\s*(?::\s*Int)?\s*=\s*(-?\d+)'
    found = re.search(pattern, text)
    if found is None:
        # A companion constant of a sibling file in the same package (HazeelCultListeners).
        for sibling in sorted(folder.glob('*.kt')):
            found = re.search(pattern, read(sibling))
            if found:
                break
    if found is None:
        raise RuntimeError(f'constant {token} not resolved')
    return int(found.group(1))


def overrides(text):
    found = []
    for member in MEMBERS:
        kotlin = re.search(r'override\s+fun\s+' + member + r'\s*\(', text)
        java = re.search(r'@Override\s+public\s+(?:final\s+)?[\w\[\]<>]+\s+' + member + r'\s*\(', text)
        if kotlin or java:
            found.append(member)
    return found


def registered():
    order = read(SCAN).split('[scan.initializable]\n', 1)[1].split('\n[', 1)[0].split()
    rows = []
    for name in order:
        path = class_source(name)
        if path is None:
            continue
        text = strip_comments(read(path))
        simple = name.split('.')[-1]
        if not re.search(r'class\s+' + re.escape(simple) + r'\b[^{]*?(?:extends\s+Quest\b|:\s*Quest\s*\()', text, re.S):
            continue
        call = re.search(r'(?:super|Quest)\s*\(\s*Quests\.([A-Z_0-9]+)\s*,([^)]*)\)', text)
        if call is None:
            raise RuntimeError(f'{name}: Quest constructor call not found')
        values = [constant(v, text, path.parent) for v in call.group(2).split(',') if v.strip()]
        if len(values) < 3:
            raise RuntimeError(f'{name}: fewer than three constructor values')
        rows.append(dict(cls=name, quest=call.group(1), index=values[0], button=values[1], points=values[2],
                         configs=values[3:], overrides=overrides(text)))
    return rows


def skills():
    text = read(SERVER / 'core/game/node/entity/skill/Skills.java')
    line = re.search(r'public static final int ATTACK = 0,[^;]*;', text, re.S).group(0)
    return {k: int(v) for k, v in re.findall(r'([A-Z_]+)\s*=\s*(\d+)', line)}


def requirements():
    text = read(SERVER / 'core/game/requirement/Requirement.kt')
    body = text[text.index('enum class QuestRequirements'):]
    body = body[body.index('{') + 1:]
    table = skills()
    rows = []
    for line in body.split('\n'):
        line = line.strip()
        if not line or line == '}':
            continue
        m = re.fullmatch(r'([A-Z_0-9]+)\s*\(\s*Quests\.([A-Z_0-9]+)\s*(.*)\)\s*,?', line)
        if m is None:
            raise RuntimeError(f'QuestRequirements: {line}')
        reqs = []
        for kind, args in re.findall(r'(SkillReq|QuestReq|QPReq)\s*\(([^()]*)\)', m.group(3)):
            parts = [a.strip() for a in args.split(',')]
            if kind == 'SkillReq':
                skill = table[parts[0].split('.')[1]]
                soft = len(parts) > 2 and parts[2] == 'true'
                reqs.append(f'Req::Skill {{ skill: {skill}, level: {int(parts[1])}, soft: {str(soft).lower()} }}')
            elif kind == 'QuestReq':
                if len(parts) != 1:
                    raise RuntimeError(f'QuestReq with a stage: {line}')
                reqs.append(f'Req::Quest {{ requirement: "{parts[0]}", stage: 100 }}')
            else:
                reqs.append(f'Req::Qp({int(parts[0])})')
        if len(reqs) != len(re.findall(r'(?:SkillReq|QuestReq|QPReq)\s*\(', m.group(3))):
            raise RuntimeError(f'QuestRequirements: unparsed requirement in {line}')
        rows.append((m.group(1), m.group(2), reqs))
    return rows


def buttons():
    text = read(SERVER / 'content/global/handlers/iface/tabs/QuestTabUtils.kt')
    body = text[text.index('private fun getNameForButton'):]
    rows = []
    for button, value in re.findall(r'^\s*(\d+)\s*->\s*(.+?)\s*$', body, re.M):
        if value.startswith('Quests.'):
            rows.append((int(button), f'Name::Quest("{value[len("Quests."):-len(".questName")]}")'))
        else:
            rows.append((int(button), f'Name::Text({value})'))
    return rows


def rust_str(text):
    return '"' + text.replace('\\', '\\\\').replace('"', '\\"') + '"'


def render():
    enum = quests_enum()
    names = {k for k, _ in enum}
    quests = registered()
    for q in quests:
        if q['quest'] not in names:
            raise RuntimeError(f'{q["cls"]}: unknown Quests.{q["quest"]}')
    reqs = requirements()
    labels = buttons()
    out = ['//! Generated by tools/port_quests.py from the pinned sources: do not edit.',
           '//! Run `python tools/port_quests.py --check` after a change to the generator.',
           'use super::{Name, Original, Req};', '',
           '/// `content.data.Quests` in declaration order (the ordinal is the position):',
           '/// the constant and its `questName` (also its `toString`).',
           f'pub const QUESTS: [(&str, &str); {len(enum)}] = [']
    out += [f'    ({rust_str(k)}, {rust_str(v)}),' for k, v in enum]
    out += ['];', '',
            "/// The Quest classes the original registers (ClassScanner's QUEST branch), in the",
            "/// class scan's order: their constructor values and the Quest members they override.",
            f'pub const ORIGINAL: [Original; {len(quests)}] = [']
    for q in quests:
        out.append('    Original {')
        out.append(f'        class: {rust_str(q["cls"])},')
        out.append(f'        quest: {rust_str(q["quest"])},')
        out.append(f'        index: {q["index"]},')
        out.append(f'        button: {q["button"]},')
        out.append(f'        points: {q["points"]},')
        out.append(f'        configs: &[{", ".join(map(str, q["configs"]))}],')
        out.append(f'        overrides: &[{", ".join(rust_str(m) for m in q["overrides"])}],')
        out.append('    },')
    out += ['];', '',
            '/// `QuestRequirements` in declaration order: the constant, its `Quests` constant',
            '/// and its requirements.',
            f'pub const REQUIREMENTS: [(&str, &str, &[Req]); {len(reqs)}] = [']
    for name, quest, rs in reqs:
        if rs:
            inner = ''.join(f'\n            {r},' for r in rs)
            out.append(f'    (\n        {rust_str(name)},\n        {rust_str(quest)},\n        &[{inner}\n        ],\n    ),')
        else:
            out.append(f'    ({rust_str(name)}, {rust_str(quest)}, &[]),')
    out += ['];', '',
            '/// `QuestTabUtils.getNameForButton`: the names of buttons 10 to 162 (any other',
            '/// button is "").',
            f'pub const BUTTON_NAMES: [(i32, Name); {len(labels)}] = [']
    out += [f'    ({b}, {v}),' for b, v in labels]
    out += ['];', '']
    return formatted('\n'.join(out))


def formatted(text):
    """The text as `cargo fmt` leaves it: rustfmt (edition 2024) over a scratch copy."""
    import tempfile
    with tempfile.TemporaryDirectory() as folder:
        scratch = pathlib.Path(folder) / 'table.rs'
        scratch.write_text(text, encoding='utf-8', newline='\n')
        result = subprocess.run(['rustfmt', '--edition', '2024', str(scratch)], capture_output=True, cwd=ROOT)
        if result.returncode:
            raise RuntimeError('rustfmt failed: ' + result.stderr.decode(errors='replace'))
        return read(scratch)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    text = render()
    if args.check:
        if not TARGET.exists() or read(TARGET) != text:
            sys.exit(f'{TARGET.relative_to(ROOT)} differs from the generator; run tools/port_quests.py')
        print('quest tables match the pinned sources.')
    else:
        TARGET.parent.mkdir(parents=True, exist_ok=True)
        TARGET.write_text(text, encoding='utf-8', newline='\n')
        print(f'wrote {TARGET.relative_to(ROOT)}')


if __name__ == '__main__':
    main()
