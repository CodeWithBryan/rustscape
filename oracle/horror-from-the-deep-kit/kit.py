"""The listener kit (oracle/content-kit/listener.py) over the quest kit's overlay (oracle/quest-kit/stand-ins), as
the Horror from the Deep listener ports build it: HorrorFromTheDeep registered through ClassScanner's QUEST branch,
and this folder's stand-ins (stand-ins/) added on top. Each own stand-in replaces the overlay file of its path, or
adds a file no other build has, in these builds only (recorded in each port's provenance at its own path).

`load(here)` returns the listener kit module with the class patched; the port's generate.py calls its `main`.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
QUEST_OVERLAY = ROOT / 'oracle/quest-kit/stand-ins'
OWN = HERE / 'stand-ins'

# The quest framework's sources, replacing the dialogue-dsl stand-ins of the same paths, and the quest class.
QUEST_SOURCES = [
    'content/region/fremennik/lighthouse/quest/horror/HorrorFromTheDeep.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]


# Entity.inCombat() (JossikLighthouseDialogueFile): recorded "inCombat" with the player, answering the case's
# "inCombat" (false when absent). Added to the quest kit overlay's Player after its getGameAttributes (this file's
# patch; the Player stays recorded at its own path).
PLAYER_ANCHOR = ' public GameAttributes getGameAttributes(){return attributes;}\n'
IN_COMBAT = (' public boolean inCombat(){Rec.emit("inCombat",oid);'
             'return Boolean.TRUE.equals(oracle.Oracle.worldValue("inCombat"));}\n')


QUEST_COMPLETE = 'fun isQuestComplete(player: Player, quest: Quests): Boolean {\n'

# GodBook (content/data/GodBook.java, compiled unchanged for JossikDialogue) calls members no case reaches: each is
# added compile-only (throwing) to the stand-in, before its closing brace. GlobalData's god book members
# (JossikDialogueFile) are recorded: getGodBook "godBook" answering what the run set, else the case's "godBook" (-1
# when absent); setGodBook(int) "setGodBook"; hasCompletedGodBook "hasCompletedGodBook" with the ordinal, answering
# the case's "godBooks" (ordinals completed).
COMPILE_ONLY = {
    'core/game/container/Container.java':
        ' public boolean containsItems(Item... items){throw new IllegalStateException("Container.containsItems is not modelled");}\n'
        ' public Item replace(Item item,int slot){throw new IllegalStateException("Container.replace is not modelled");}\n',
    'core/game/node/item/Item.java':
        ' public int getSlot(){throw new IllegalStateException("Item.getSlot is not modelled");}\n'
        ' public int getCharge(){throw new IllegalStateException("Item.getCharge is not modelled");}\n',
    'core/game/node/entity/player/link/GlobalData.java':
        ' private Integer godBook;\n'
        ' public int getGodBook(){Rec.emit("godBook",oid);if(godBook==null){Object v=oracle.Oracle.worldValue("godBook");godBook=v==null?-1:Rec.n(v);}return godBook;}\n'
        ' public void setGodBook(int value){Rec.emit("setGodBook",oid,value);godBook=value;}\n'
        ' public boolean hasCompletedGodBook(content.data.GodBook book){Rec.emit("hasCompletedGodBook",oid,book.ordinal());'
        'Object v=oracle.Oracle.worldValue("godBooks");return v instanceof java.util.List&&((java.util.List<?>)v).stream().anyMatch(o->Rec.n(o)==book.ordinal());}\n'
        ' public void setGodBook(content.data.GodBook book){throw new IllegalStateException("GlobalData.setGodBook(GodBook) is not modelled");}\n'
        ' public boolean[] getGodPages(){throw new IllegalStateException("GlobalData.getGodPages is not modelled");}\n'
        ' public void setGodPages(boolean[] pages){throw new IllegalStateException("GlobalData.setGodPages is not modelled");}\n',
}


def _before_last_brace(name, text):
    at = text.rstrip().rfind('}')
    if at < 0:
        raise RuntimeError(f'the stand-in {name} changed: the Horror from the Deep patch no longer applies')
    return text[:at] + COMPILE_ONLY[name] + text[at:]


def _once(text, old, new):
    if text.count(old) != 1:
        raise RuntimeError('the quest kit Player changed: the Horror from the Deep patch no longer applies')
    return text.replace(old, new)


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load(god_book=False):
    """`god_book`: the build compiles GodBook.java (JossikDialogue): its patches below are applied."""
    kit = _load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
    # The quest kit's overlay InterfaceManager already has open(Component) (recorded "openComponent"): the listener
    # kit's patch adding one is not applied (as death-plateau-interaction-listener).
    kit.PATCHES = [p for p in kit.PATCHES if p[0] != 'core/game/node/entity/player/link/InterfaceManager.java']
    # The quest kit's ContentAPI has anyInEquipment, which the listener kit's ContentAPIDoors.kt also has: this
    # build drops the quest kit's copy, so the member is defined once (the listener kit's).
    kit_patch = kit.patch

    def patch(name, text):
        text = kit_patch(name, text)
        if god_book and name in COMPILE_ONLY and COMPILE_ONLY[name] not in text:
            text = _before_last_brace(name, text)
        if name == 'core/api/ContentAPI.kt':
            at = text.find('\nfun anyInEquipment(player: Player, vararg ids: Int): Boolean {\n')
            if at >= 0:
                text = text[:at + 1] + text[text.index('\n}\n', at) + 3:]
        return text

    kit.patch = patch
    base = kit.ListenerKit

    class Kit(base):
        def __init__(self, unchanged=(), overlay=None):
            super().__init__(unchanged, overlay)
            player = 'core/game/node/entity/player/Player.java'
            self.overlay[player] = _once(self.overlay[player], PLAYER_ANCHOR, PLAYER_ANCHOR + IN_COMBAT)
            if god_book:
                # GodBook.java static-imports ContentAPIKt.isQuestComplete: its original text moves from the overlay's
                # ContentAPIContent.kt to its ContentAPI.kt (as the quest kit moves inInventory, getVarp and freeSlots).
                content, api = 'core/api/ContentAPIContent.kt', 'core/api/ContentAPI.kt'
                text = self.overlay[content]
                at = text.find(QUEST_COMPLETE)
                if at < 0 or text.count(QUEST_COMPLETE) != 1:
                    raise RuntimeError(f'the stand-in {content} changed: the Horror from the Deep patch no longer applies')
                end = text.index('\n}\n', at) + 3
                self.overlay[content] = text[:at] + text[end:]
                self.overlay[api] = self.overlay[api].rstrip('\n') + '\n\n' + text[at:end]
                container = 'core/game/container/Container.java'
                self.overlay[container] = _before_last_brace(container, self.overlay[container])
            own, deps = self.read_stand_ins(OWN)
            for name, text in own.items():
                if name in self.overlay:
                    # Replacing the overlay's file: recorded at its own path in place of the overlay's.
                    del kit.c.SOURCES[kit.rel(QUEST_OVERLAY / name)]
                    self.overlay[name] = text
                    kit.c.SOURCES[kit.rel(OWN / name)] = self.files[kit.rel(OWN / name)]
                    kit.c.SOURCES.update(deps[name])
                else:
                    # A class no other build has: a kit stand-in, recorded (at its own path) when initialised.
                    self.stand_ins[name], self.deps[name] = text, deps[name]
                    self.paths[name] = kit.rel(OWN / name)

    kit.ListenerKit = Kit
    return kit
