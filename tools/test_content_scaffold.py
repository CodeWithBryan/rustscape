"""Tests of tools/content_scaffold.py's reading of the original sources, over the pinned files.

    python tools/test_content_scaffold.py

Needs the pinned reference checkout (`cargo xtask bootstrap`). Run by `cargo test -p xtask --test all
suite::content_scaffold::` (CI's Rust test job has the checkout). The scaffold reads source text, not a parse tree:
these cases pin what it must read right (indented declarations, qualified superclasses, the `open` arguments) and
where it must stop rather than guess (docs/content-porting.md).
"""
import pathlib
import re
import sys
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools'))
import content_scaffold as s  # noqa: E402

LUMBRIDGE = 'content/region/misthalin/lumbridge/'
MILLIE = LUMBRIDGE + 'quest/cooksassistant/MillieMillerDialogue.kt'
GILLIE = LUMBRIDGE + 'quest/cooksassistant/GillieGroatsDialogue.kt'


def read(relative):
    return (s.SERVER / relative).read_text(encoding='utf-8')


def ported_sources():
    """{topic: the original sources} of every content port (each oracle/<topic>/generate.py's SOURCES)."""
    out = {}
    for generator in sorted((ROOT / 'oracle').glob('*/generate.py')):
        text = generator.read_text(encoding='utf-8')
        if 'content-kit/dialogue.py' in text:
            found = re.search(r'(?s)^SOURCES = \[(.*?)\]', text, re.M)
            out[generator.parent.name] = re.findall(r"'([^']+)'", re.sub(r'#[^\n]*', '', found.group(1)))
    return out


def host_calls(relative):
    """(calls the scaffold would put in a Host of the port's own, calls a shared service answers)."""
    text = read(relative)
    found = s.classes(text)
    return s.split_shared(s.outside_calls(text, {n for n, _ in found}, []))


# Pinned sources of top-level functions only (no class to declare) that a port compiles unchanged: the Burthorpe
# villagers' `toIntArray` (core/api/ApiExtensions.kt), or of a Java enum alone, which the class reader does not list
# (the goblin generals' GrubFoot).
TOP_LEVEL = {'core/api/ApiExtensions.kt', 'content/region/asgarnia/goblinvillage/quest/goblindiplomacy/GrubFoot.java'}


class Classes(unittest.TestCase):
    def test_indented_kotlin_with_a_qualified_superclass(self):
        # Every line of MillieMillerDialogue.kt starts with a space; its superclass is core.game.dialogue.DialoguePlugin.
        self.assertTrue(read(MILLIE).startswith(' package'))
        self.assertEqual(s.classes(read(MILLIE)), [('MillieMillerDialogue', 'DialoguePlugin')])

    def test_gillie(self):
        self.assertEqual(s.classes(read(GILLIE)), [('GillieGroatsDialogue', 'DialoguePlugin')])

    def test_qualified_superclasses_elsewhere(self):
        for relative in ['content/global/activity/penguinhns/LarryHandler.kt', 'content/global/skill/construction/EstateAgentDialogue.kt']:
            with self.subTest(relative):
                self.assertIn('DialoguePlugin', [superclass for _, superclass in s.classes(read(relative))])

    def test_commented_out_source_declares_nothing(self):
        # The whole file is inside a block comment.
        self.assertEqual(s.classes(read('content/global/handlers/iface/ShoppingPlugin.java')), [])

    def test_nested_classes_and_class_literals_are_not_top_level(self):
        text = 'package a\nclass Outer : Base() {\n    class Inner : Other()\n    val k = Outer::class\n}\n'
        self.assertEqual(s.classes(text), [('Outer', 'Base')])
        java = 'package a;\npublic final class Top extends Base {\n static class In {}\n Object k = Top.class;\n}\n'
        self.assertEqual(s.classes(java), [('Top', 'Base')])

    def test_unreadable_declaration_fails_loudly(self):
        with self.assertRaises(SystemExit) as raised:
            s.classes('package a\nmystery class Odd : Base()\n')
        self.assertIn('line 2', str(raised.exception))

    def test_every_port_reads_its_dialogue_class(self):
        # Each source of a port declares a class; together they declare a dialogue (a port may add an option handler).
        ports = ported_sources()
        self.assertTrue(ports)
        dialogue = ('DialoguePlugin', 'SimpleDialoguePlugin', 'DialogueLabeller', 'DialogueFile', 'DialogueBuilderFile')
        for topic, sources in ports.items():
            with self.subTest(topic):
                found = [c for relative in sources for c in s.classes(read(relative))]
                self.assertTrue(all(s.classes(read(relative)) for relative in sources if relative not in TOP_LEVEL),
                                sources)
                for relative in set(sources) & TOP_LEVEL:
                    self.assertFalse(s.classes(read(relative)), f'{relative} declares a class: drop it from TOP_LEVEL')
                # A dialogue a plugin defines from its newInstance (the port's DEFINED_BY) is a nested class there.
                nested = any(re.search(r'\bclass\s+\w+\s+(?:extends|:)\s+(?:%s)\b' % '|'.join(dialogue), read(relative))
                             for relative in sources)
                self.assertTrue(any(superclass in dialogue for _, superclass in found) or nested, found)

    def test_every_pinned_content_source_reads_but_one(self):
        # The pinned content tree: every file reads except the one whose header nests parentheses deeper than the
        # pattern reads (a function-typed constructor parameter), which stops the scaffold at its line.
        refused, count = {}, 0
        for path in sorted((s.SERVER / 'content').rglob('*')):
            if path.suffix in ('.kt', '.java'):
                count += 1
                try:
                    s.classes(path.read_text(encoding='utf-8', errors='replace'))
                except SystemExit as e:
                    refused[path.relative_to(s.SERVER).as_posix()] = str(e).split(':')[0]
        self.assertEqual(count, 2766)
        self.assertEqual(refused, {'content/global/skill/skillcapeperks/SkillcapePerks.kt': 'cannot read the class declaration at line 29'})

    def test_headers_it_cannot_read_fail_loudly(self):
        for header in ['class A<T : Comparable<T>> : B()', 'class A(x: Int = f(g(1))) : B()', 'class A(f: ((Int) -> Unit)? = null) {}']:
            with self.subTest(header), self.assertRaises(SystemExit):
                s.classes(header)
        # A header that ends at its line is a class without a superclass, not an unread one.
        self.assertEqual(s.classes('data class Pit(val a: Int)\nval x = 1\n'), [('Pit', None)])
        self.assertEqual(s.classes('class A(val a: Int)\n    : B()\n'), [('A', 'B')])


class Areas(unittest.TestCase):
    def test_area_is_the_place(self):
        for relative, area in [
            ('content/region/misthalin/lumbridge/dialogue/GeeDialogue.java', 'lumbridge'),
            (GILLIE, 'lumbridge'),
            ('content/region/asgarnia/dialogue/CapelessMasterCrafterDialogue.kt', 'asgarnia'),
            ('content/region/desert/quest/curseofzaros/CurseOfZaros.kt', 'desert'),
            ('content/region/asgarnia/handlers/CraftingGuildListeners.kt', 'asgarnia'),
            ('content/region/morytania/werewolfagility/AgilityBossDialogue.kt', 'werewolfagility'),
            ('content/global/dialogue/GardenerDialoguePlugin.kt', 'global'),
        ]:
            with self.subTest(relative):
                self.assertEqual(s.area_of(relative), area)

    def test_undecidable_area_fails_loudly(self):
        for relative in ['content/region/misthalin/Odd.kt', 'core/game/Thing.kt', 'content/Top.kt']:
            with self.subTest(relative), self.assertRaises(SystemExit):
                s.area_of(relative)

    def test_no_pinned_source_lands_in_a_role_area(self):
        for path in (s.SERVER / 'content').rglob('*'):
            if path.suffix in ('.kt', '.java'):
                self.assertNotIn(s.area_of(path.relative_to(s.SERVER).as_posix()), s.KINGDOM_ROLE_FOLDERS)

    def test_existing_ports_keep_their_folder(self):
        # Each port's module sits in world/content/<area>/ with the area the scaffold gives its first source.
        content = ROOT / 'crates/server/src/world/content'
        modules = {}
        for module in content.glob('*/*.rs'):
            found = re.search(r'pub const PORT: content::Port = content::Port \{[^}]*topic: "([^"]+)"', module.read_text(encoding='utf-8'))
            if found:
                modules[found.group(1)] = module.parent.name
        self.assertTrue(modules)
        for topic, sources in ported_sources().items():
            if topic in modules:
                with self.subTest(topic):
                    self.assertEqual(s.area_of(sources[0]), modules[topic])


class OutsideCalls(unittest.TestCase):
    def test_millie_needs_no_host(self):
        # Fully qualified FacialExpression and ServerConstants are the library and a shared service, not calls out.
        own, shared = host_calls(MILLIE)
        self.assertEqual(own, [])
        self.assertEqual([call for call, _ in shared], ['ServerConstants.SERVER_NAME'])

    def test_gillie_reads_its_arguments_not_a_service(self):
        # `if (args.size == 2) milk = true`: the vararg parameter of open.
        self.assertIn('args.size', read(GILLIE))
        self.assertEqual(host_calls(GILLIE), ([], []))

    def test_java_varargs_parameter(self):
        text = ('package a;\nclass D extends DialoguePlugin {\n'
                ' public boolean open(Object... args) { if (args.length > 1) return true; return false; }\n}\n')
        self.assertEqual(s.outside_calls(text, {'D'}), [])

    def test_a_real_call_out_is_still_reported(self):
        text = ('package a\nclass D : DialoguePlugin() {\n'
                '    override fun open(vararg args: Any?): Boolean { player.questRepository.getStage("x"); return true }\n}\n')
        self.assertEqual(s.outside_calls(text, {'D'}), ['player.questRepository.getStage("")'])

    def test_no_host_trait_for_millie_or_gillie(self):
        for relative in (MILLIE, GILLIE):
            with self.subTest(relative):
                text = read(relative)
                found = s.classes(text)
                own, shared = host_calls(relative)
                package = re.search(r'(?m)^\s*package\s+([\w.]+)', text).group(1) + '.'
                module = s.native_module(relative, s.kebab(found[0][0]), found, [], s.ids_of(text), own, shared, package)
                self.assertNotIn('pub trait Host', module)
                self.assertIn(package + found[0][0], module)


class Quests(unittest.TestCase):
    """The quest kind (docs/quest-kit.md, section 1): what it reads and where it stops. None of these writes a file:
    each stops before its first write."""

    def run_quest(self, source):
        import argparse
        import contextlib
        import io
        args = argparse.Namespace(source=source, topic=None, area=None, force=False)
        out = io.StringIO()
        with contextlib.redirect_stdout(out), self.assertRaises(SystemExit) as stop:
            s.quest_main(args)
        return out.getvalue(), str(stop.exception.code)

    def test_cooks_assistant_row(self):
        row = s.quest_row('CooksAssistant')
        self.assertEqual((row['quest'], row['index'], row['button'], row['points'], row['configs']),
                         ('COOKS_ASSISTANT', 15, 14, 1, [29, 0, 1, 2]))
        self.assertEqual(s.quest_row(LUMBRIDGE + 'quest/cooksassistant/CooksAssistant.kt')['cls'], row['cls'])

    def test_the_cook_drives_the_guide_only_reads(self):
        out, stop = self.run_quest('CooksAssistant')
        # The cook is joined (its module exists, so the first write stops); the Guide, which only reads the quest, is
        # listed without being joined (one driving dialogue, so no stop for a second one).
        self.assertIn('lumbridge_cook_dialogue.rs exists', stop)
        self.assertIn('LumbridgeGuideDialogue (DialoguePlugin, scanned)', out)
        self.assertIn('THE_LOST_TRIBE', out)
        self.assertNotIn('SHEEP_SHEARER', out.split('Other quests')[1])

    def test_a_dialogue_file_driver_stops(self):
        _, stop = self.run_quest('SheepShearer')
        self.assertIn('SSFredTheFarmerDialogue.kt', stop)
        self.assertIn('Dialogue files drive the quest', stop)

    def test_an_unregistered_class_stops(self):
        _, stop = self.run_quest('NoSuchQuest')
        self.assertIn('0 registered quest classes named NoSuchQuest', stop)

    def test_drivers_are_writes(self):
        writes = ['player?.questRepository?.getQuest(Quests.COOKS_ASSISTANT)?.start(player!!)',
                  'player.questRepository.getQuest(Quests.THE_LOST_TRIBE).setStage(player,20)',
                  'end().also { player?.questRepository?.getQuest(Quests.COOKS_ASSISTANT)?.finish(player!!) }',
                  'startQuest(player, Quests.X)', 'setQuestStage(player, Quests.X, 90)', 'finishQuest(player, Quests.X)']
        reads = ['player?.questRepository?.getQuest(Quests.COOKS_ASSISTANT)!!.getStage(player) <= 0',
                 'isQuestComplete(player, Quests.X)', 'getQuestStage(player, Quests.X) in 1..99',
                 'player.questRepository.getStage(Quests.X)']
        for line in writes:
            with self.subTest(line):
                self.assertRegex(line, s.QUEST_DRIVERS)
        for line in reads:
            with self.subTest(line):
                self.assertNotRegex(line, s.QUEST_DRIVERS)


if __name__ == '__main__':
    if not s.SERVER.is_dir():
        sys.exit(f'{s.SERVER} is missing: run `cargo xtask bootstrap` first')
    unittest.main()
