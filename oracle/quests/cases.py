"""Designed cases for the quest framework corpus.

A case registers quests (CaseQuest objects with recorded overrides, or the unchanged
CooksAssistant), builds its players' QuestRepositories, then runs operations. `cases()`
yields (case, sweep): sweep is the index of the operation whose recorded calls fail
one at a time in the failure pass, or None.
"""


def quest(constant, index, button, points, configs, when='before', **overrides):
    return dict(kind='case', quest=constant, index=index, button=button, points=points, configs=list(configs), when=when, overrides=overrides)


def cooks(when='before'):
    return dict(kind='cooks', quest='COOKS_ASSISTANT', when=when)


def wolf(when='before'):
    return dict(kind='wolf', quest='WOLF_WHISTLE', when=when)


def druidic(when='before'):
    return dict(kind='druidic', quest='DRUIDIC_RITUAL', when=when)


def deathplateau(when='before'):
    return dict(kind='deathplateau', quest='DEATH_PLATEAU', when=when)
def priest(when='before'):
    return dict(kind='priest', quest='PRIEST_IN_PERIL', when=when)
def sheep(when='before'):
    return dict(kind='sheep', quest='SHEEP_SHEARER', when=when)
def witch(when='before'):
    return dict(kind='witch', quest='WITCHS_POTION', when=when)
def doric(when='before'):
    return dict(kind='doric', quest='DORICS_QUEST', when=when)
def vampire(when='before'):
    return dict(kind='vampire', quest='VAMPIRE_SLAYER', when=when)
def pirate(when='before'):
    return dict(kind='pirate', quest='PIRATES_TREASURE', when=when)
def ghost(when='before'):
    return dict(kind='ghost', quest='THE_RESTLESS_GHOST', when=when)
def bkf(when='before'):
    return dict(kind='bkf', quest='BLACK_KNIGHTS_FORTRESS', when=when)
def sword(when='before'):
    return dict(kind='sword', quest='THE_KNIGHTS_SWORD', when=when)
def goblin(when='before'):
    return dict(kind='goblin', quest='GOBLIN_DIPLOMACY', when=when)

def romeo(when='before'):
    return dict(kind='romeo', quest='ROMEO_JULIET', when=when)
def nature(when='before'):
    return dict(kind='nature', quest='NATURE_SPIRIT', when=when)
def fenk(when='before'):
    return dict(kind='fenk', quest='CREATURE_OF_FENKENSTRAIN', when=when)
def haunted(when='before'):
    return dict(kind='haunted', quest='HAUNTED_MINE', when=when)
def tears(when='before'):
    return dict(kind='tears', quest='TEARS_OF_GUTHIX', when=when)
def witchhouse(when='before'):
    return dict(kind='witchhouse', quest='WITCHS_HOUSE', when=when)
def scorpion(when='before'):
    return dict(kind='scorpion', quest='SCORPION_CATCHER', when=when)


def jungle(when='before'):
    return dict(kind='jungle', quest='JUNGLE_POTION', when=when)


def merlin(when='before'):
    return dict(kind='merlin', quest='MERLINS_CRYSTAL', when=when)


def hazeel(when='before'):
    return dict(kind='hazeel', quest='HAZEEL_CULT', when=when)


def arena(when='before'):
    return dict(kind='arena', quest='FIGHT_ARENA', when=when)


def herder(when='before'):
    return dict(kind='herder', quest='SHEEP_HERDER', when=when)


def arrav(when='before'):
    return dict(kind='arrav', quest='SHIELD_OF_ARRAV', when=when)
def ernest(when='before'):
    return dict(kind='ernest', quest='ERNEST_THE_CHICKEN', when=when)
def gertrude(when='before'):
    return dict(kind='gertrude', quest='GERTRUDES_CAT', when=when)


def prince(when='before'):
    return dict(kind='prince', quest='PRINCE_ALI_RESCUE', when=when)
def dragon(when='before'):
    return dict(kind='dragon', quest='DRAGON_SLAYER', when=when)


def lost(when='before'):
    return dict(kind='lost', quest='LOST_CITY', when=when)
def plague(when='before'):
    return dict(kind='plague', quest='PLAGUE_CITY', when=when)
def imp(when='before'):
    return dict(kind='imp', quest='IMP_CATCHER', when=when)
def tribe(when='before'):
    return dict(kind='tribe', quest='THE_LOST_TRIBE', when=when)
def fremennik(when='before'):
    return dict(kind='fremennik', quest='THE_FREMENNIK_TRIALS', when=when)


def digsite(when='before'):
    return dict(kind='digsite', quest='THE_DIG_SITE', when=when)


def desert(when='before'):
    return dict(kind='desert', quest='DESERT_TREASURE', when=when)


def horror(when='before'):
    return dict(kind='horror', quest='HORROR_FROM_THE_DEEP', when=when)


def waterfall(when='before'):
    return dict(kind='waterfall', quest='WATERFALL_QUEST', when=when)


def monks(when='before'):
    return dict(kind='monks', quest='MONKS_FRIEND', when=when)


def clock(when='before'):
    return dict(kind='clock', quest='CLOCK_TOWER', when=when)


def tree(when='before'):
    return dict(kind='tree', quest='TREE_GNOME_VILLAGE', when=when)


def heroes(when='before'):
    return dict(kind='heroes', quest='HEROES_QUEST', when=when)


def troll(when='before'):
    return dict(kind='troll', quest='TROLL_STRONGHOLD', when=when)


def crest(when='before'):
    return dict(kind='crest', quest='FAMILY_CREST', when=when)


def rune(when='before'):
    return dict(kind='rune', quest='RUNE_MYSTERIES', when=when)


def player(name='tracer', stages=(), points=0, levels=None, inventory=None, attributes=None, dynamic=None, varps=None,
           room=None, location=None, bank=None, equipment=None, ds=None, scenery=None, now=None, total_xp=None,
           bank2=None):
    out = dict(name=name, stages=[list(s) for s in stages], points=points)
    if bank2:
        out['bankSecondary'] = {str(k): v for k, v in bank2.items()}
    if now is not None:
        out['now'] = now
    if total_xp is not None:
        out['totalXp'] = total_xp
    if scenery is not None:
        out['scenery'] = scenery
    if bank:
        out['bank'] = {str(k): v for k, v in bank.items()}
    if equipment:
        out['equipment'] = {str(k): v for k, v in equipment.items()}
    if ds:
        out['dsAttributes'] = list(ds)
    if location:
        out['location'] = list(location)
    if dynamic:
        out['dynamic'] = {str(k): v for k, v in dynamic.items()}
    if varps:
        out['varps'] = {str(k): v for k, v in varps.items()}
    if room is not None:
        out['room'] = room
    if levels:
        out['levels'] = {str(k): v for k, v in levels.items()}
    if inventory:
        out['inventory'] = {str(k): v for k, v in inventory.items()}
    if attributes:
        out['attributes'] = attributes
    return out


def case(quests, ops, players=None, online=None):
    return dict(quests=quests, players=players or [player()], online=online or [], ops=ops)


DORIC = quest('DORICS_QUEST', 17, 16, 1, [31, 0, 1, 100])
SHEEP = quest('SHEEP_SHEARER', 28, 27, 1, [179, 0, 20, 21])
VAMPIRE = quest('VAMPIRE_SLAYER', 30, 29, 3, [178, 0, 1, 3])
GHOST = quest('THE_RESTLESS_GHOST', 25, 24, 1, [107, 0, 4, 5])
TEARS = quest('TEARS_OF_GUTHIX', 120, 119, 1, [449, 451, 0, 1, 2])
RUNE = quest('RUNE_MYSTERIES', 27, 26, 1, [63, 0, 1, 6])

NEEDED_EVENTS = ['varp', 'varbit', 'jingle', 'log', 'api_message', 'stat_level', 'open_interface', 'close_interface',
                 'interface_text', 'string', 'packet_message', 'run_script', 'item_zoom', 'open_component', 'player_message',
                 'player_by_name', 'attribute', 'remove_attribute', 'inventory_contains', 'add_experience', 'print_stack_trace',
                 'custom_config', 'update_varps', 'has_requirements', 'reset', 'close_event', 'new_instance', 'new_random',
                 'get_varp', 'skill_level', 'static_level', 'inventory_add', 'open_info_bars', 'close_chatbox',
                 'queue_script', 'location', 'npc_create', 'open_dialogue', 'stop_executing', 'define_plugin', 'item_zoom_amount',
                 'game_attribute', 'game_remove_attribute', 'inventory_add_item', 'ground_create', 'bank_contains', 'equipment_contains',
                 'ds_attribute', 'add_item_or_drop', 'random_next_int', 'has_familiar', 'summon', 'add_item_or_bank',
                 'hook', 'unhook', 'in_equipment', 'get_varbit', 'inventory_amount', 'model', 'angle', 'set_attribute', 'in_bank',
                 'current_time_millis', 'total_xp', 'combat_level', 'npc_new', 'npc_walks', 'npc_respawn', 'npc_init',
                 'npc_direction']
NEEDED_OPS = ['start', 'draw_journal', 'finish', 'line', 'line_crossed', 'limit_scrolling', 'draw_reward', 'set_stage', 'get_config',
              'is_started', 'is_completed', 'get_stage', 'has_requirements', 'to_string', 'close_reward', 'scan', 'sync_tab',
              'repo_set_stage', 'repo_set_stage_nonmonotonic', 'increment_points', 'dock_points', 'sync_points', 'available_points',
              'for_button', 'for_index', 'has_completed_all', 'is_complete', 'has_started', 'stage_of', 'repo_get_stage', 'get_quest',
              'run_queued', 'login', 'points', 'evaluate', 'api_points', 'api_stage', 'api_set_stage', 'api_in_progress', 'api_started', 'api_complete',
              'api_get_quest', 'api_start', 'api_finish', 'api_has_req', 'api_has_quest_req', 'api_require', 'show_requirements',
              'command', 'login', 'reset']


def op(name, **fields):
    if 'lambda_' in fields:
        fields['lambda'] = fields.pop('lambda_')
    return dict(op=name, **fields)


def base_cases():
    # start: the monotonic stage write, then the tab (points varp, each quest's varp or varbit).
    yield case([DORIC, TEARS, GHOST], [op('start', quest='DORICS_QUEST'), op('start', quest='TEARS_OF_GUTHIX')]), 1
    yield case([DORIC, SHEEP], [op('start', quest='SHEEP_SHEARER')], [player(stages=[(28, 20)])]), 0
    # drawJournal's 311 empty lines and title.
    yield case([GHOST], [op('draw_journal', quest='THE_RESTLESS_GHOST', stage=4)]), None
    # finish: the reward screen, the stage, the points, the tab, the close event, the jingle.
    closing = quest('PRINCE_ALI_RESCUE', 24, 23, 3, [273, 0, 1, 110], questCloseEvent=True)
    yield case([DORIC, closing], [op('finish', quest='PRINCE_ALI_RESCUE'), op('close_reward')], [player(points=4)]), 0
    yield case([DORIC], [op('finish', quest='DORICS_QUEST'), op('finish', quest='DORICS_QUEST'), op('close_reward')]), None
    yield case([DORIC], [op('finish', quest='DORICS_QUEST')], [player(stages=[(17, 150)], points=2)]), None
    # A quest object that is not registered: isComplete logs, the stage write fails unboxing.
    yield case([DORIC, quest('IMP_CATCHER', 21, 20, 1, [160, 0, 1, 2], when='none')], [op('finish', quest='IMP_CATCHER')]), 0
    # Journal lines.
    messages = ['Plain text', 'I need !!red?? and %%bright%% and &&blue', 'A<n>split<n>line', 'Two<br><br>parts', 'Trailing<n>',
                '<n>Leading', '<red>Red tag<blue>Blue tag', '---Struck/-- then normal', 'Mixed<n>---struck/--<n>!!red??',
                '', '<n>', 'A<n><n>B', 'Only <br> one break']
    ops = [op('line', quest='DORICS_QUEST', message=m, line=12 + i) for i, m in enumerate(messages)]
    ops += [op('line_crossed', quest='DORICS_QUEST', message=m, line=40 + i, crossed=bool(i % 2)) for i, m in enumerate(messages)]
    yield case([DORIC], ops), None
    yield case([DORIC], [op('line', quest='DORICS_QUEST', message='A<n>B<n>C', line=2147483647)]), 0
    yield case([DORIC], [op('limit_scrolling', quest='DORICS_QUEST', line=30, top=True),
                         op('limit_scrolling', quest='DORICS_QUEST', line=5, top=False),
                         op('limit_scrolling', quest='DORICS_QUEST', line=-2147483648, top=False),
                         op('draw_reward', quest='DORICS_QUEST', text='1 Quest Point', line=10)]), 0
    # setStage, getStage, isStarted, isCompleted at the stage boundaries.
    for stage in [0, 1, 99, 100, 150, -3]:
        yield case([DORIC], [op('get_stage', quest='DORICS_QUEST'), op('is_started', quest='DORICS_QUEST'),
                             op('is_completed', quest='DORICS_QUEST'), op('set_stage', quest='DORICS_QUEST', stage=50),
                             op('get_stage', quest='DORICS_QUEST')], [player(stages=[(17, stage)])]), None
    # The stage of a quest registered after the repository was built: unboxing a missing index.
    late = quest('VAMPIRE_SLAYER', 30, 29, 3, [178, 0, 1, 3], when='after')
    yield case([DORIC, late], [op('get_stage', quest='VAMPIRE_SLAYER'), op('is_started', quest='VAMPIRE_SLAYER'),
                               op('set_stage', quest='VAMPIRE_SLAYER', stage=10), op('sync_tab')]), None
    # getConfig: too short, four values, five, six, none.
    for shape in [[1, 2, 3], [5, 6, 7, 8], [9, 10, 11, 12, 13], [1, 2, 3, 4, 5, 6], []]:
        q = quest('WITCHS_POTION', 31, 30, 1, shape)
        yield case([q], [op('get_config', quest='WITCHS_POTION', stage=s) for s in [0, 1, 50, 99, 100, 101, -1]]), None
    yield case([quest('WITCHS_POTION', 31, 30, 1, [1, 2, 3])], [op('sync_tab')]), None
    # hasRequirements and toString.
    gated = quest('LOST_CITY', 83, 82, 3, [147, 0, 1, 6], hasRequirements=False)
    yield case([DORIC, gated], [op('has_requirements', quest='DORICS_QUEST'), op('has_requirements', quest='LOST_CITY'),
                                op('to_string', quest='DORICS_QUEST'), op('to_string', quest='LOST_CITY')]), None
    yield case([quest('WOLF_WHISTLE', 146, 145, 1, [])], [op('to_string', quest='WOLF_WHISTLE')]), None


def repository_cases():
    custom = [
        quest('GOBLIN_DIPLOMACY', 20, 19, 5, [], getConfig=[62, 6]),
        quest('PIRATES_TREASURE', 23, 22, 2, [71, 0, 1, 4], getConfig=[0, 2085, 3], updateVarps=True),
        DORIC, TEARS, RUNE,
    ]
    yield case(custom, [op('sync_tab')], [player(stages=[(17, 100), (120, 50)], points=7)]), 0
    yield case([quest('GOBLIN_DIPLOMACY', 20, 19, 5, [], getConfig=[62]), DORIC], [op('sync_tab')]), 0
    yield case([quest('GOBLIN_DIPLOMACY', 20, 19, 5, [], getConfig=[]), DORIC], [op('sync_tab')]), None
    yield case([DORIC, SHEEP, GHOST], [
        op('repo_set_stage', quest='SHEEP_SHEARER', stage=10), op('repo_set_stage', quest='SHEEP_SHEARER', stage=10),
        op('repo_set_stage', quest='SHEEP_SHEARER', stage=5), op('repo_set_stage_nonmonotonic', quest='SHEEP_SHEARER', stage=3),
        op('repo_get_stage', quest='SHEEP_SHEARER'), op('increment_points', value=2147483647), op('increment_points', value=1),
        op('points'), op('dock_points', value=5), op('sync_points'), op('points'), op('available_points'),
        op('has_completed_all'), op('stage_of', quest='SHEEP_SHEARER'), op('stage_of', quest='DRAGON_SLAYER'),
        op('get_quest', quest='DORICS_QUEST'), op('get_quest', quest='DRAGON_SLAYER')]), 2
    yield case([DORIC, SHEEP], [op('is_complete', quest='DORICS_QUEST'), op('is_complete', quest='DRAGON_SLAYER'),
                                op('has_started', quest='SHEEP_SHEARER'), op('has_started', quest='DRAGON_SLAYER')],
               [player(stages=[(17, 100), (28, 1)])]), 1
    # Points past Integer.MAX_VALUE and syncPoints over completed quests only.
    big = quest('LEGENDS_QUEST', 82, 81, 2147483647, [139, 0, 1, 180])
    yield case([big, DORIC, quest('HEROES_QUEST', 75, 74, 1, [188, 0, 1, 15])], [
        op('available_points'), op('sync_points'), op('points'), op('has_completed_all')],
        [player(stages=[(82, 100), (17, 100), (75, 99)])]), None
    # Button and index lookups: the first in the enum's order wins.
    twins = [quest('MERLINS_CRYSTAL', 87, 30, 6, [14, 0, 1, 7]), quest('ROMEO_JULIET', 26, 30, 5, [144, 0, 1, 100]),
             quest('ERNEST_THE_CHICKEN', 26, 18, 4, [32, 0, 1, 3])]
    yield case(twins, [op('for_button', button=30), op('for_button', button=18), op('for_button', button=999),
                       op('for_index', index=26), op('for_index', index=87), op('for_index', index=-1)]), None
    # A replacement registration and the map's iteration order through a resize.
    names = ['DEMON_SLAYER', 'DRAGON_SLAYER', 'IMP_CATCHER', 'THE_KNIGHTS_SWORD', 'PRINCE_ALI_RESCUE', 'SHIELD_OF_ARRAV',
             'VAMPIRE_SLAYER', 'ANIMAL_MAGNETISM', 'BIOHAZARD', 'CABIN_FEVER', 'CLOCK_TOWER', 'CONTACT', 'DEATH_PLATEAU',
             'DESERT_TREASURE', 'DRUIDIC_RITUAL']
    many = [quest(name, i, i - 1, 1, [100 + i, 0, 1, 2]) for i, name in enumerate(names, start=40)]
    yield case(many + [quest('DEMON_SLAYER', 16, 15, 3, [222, 0, 1, 3])], [op('sync_tab'), op('available_points')],
               [player(stages=[(1000, 3), (-5, 2), (33, 100), (17, 1)])]), None


def requirement_cases():
    levels = {0: 20, 14: 10, 12: 31, 8: 36, 5: 31, 10: 10}
    for req in [['skill', 14, 10, True], ['skill', 14, 11, False], ['qp', 0], ['qp', 3], ['qp', 99999], ['qpc', 5],
                ['quest', 'COOK_ASSIST', 100], ['quest', 'COOK_ASSIST', 10], ['quest', 'HERO', 100], ['quest', 'LOST_CITY', 100],
                ['quest', 'LEGEND', 100], ['quest', 'GRAIL', 100]]:
        sweep = 0 if req[0] in ('skill', 'qp') or req[1] in ('HERO', 'COOK_ASSIST') else None
        yield case([cooks(), DORIC], [op('evaluate', req=req)], [player(stages=[(15, 10)], points=2, levels=levels)]), sweep


def api_cases():
    yield case([cooks(), DORIC], [
        op('api_points'), op('api_stage', quest='COOKS_ASSISTANT'), op('api_stage', quest='SHEEP_SHEARER'),
        op('api_in_progress', quest='COOKS_ASSISTANT', start=10, end=10), op('api_in_progress', quest='COOKS_ASSISTANT', start=11, end=99),
        op('api_started', quest='COOKS_ASSISTANT'), op('api_started', quest='SHEEP_SHEARER'),
        op('api_complete', quest='DORICS_QUEST'), op('api_complete', quest='COOKS_ASSISTANT'),
        op('api_get_quest', quest='DORICS_QUEST'), op('api_get_quest', quest='SHEEP_SHEARER'),
        op('api_set_stage', quest='COOKS_ASSISTANT', stage=20), op('api_set_stage', quest='SHEEP_SHEARER', stage=20),
        op('api_require', quest='DORICS_QUEST', message='to use this.'), op('api_require', quest='COOKS_ASSISTANT', message='first.')],
        [player(stages=[(15, 10), (17, 150)], points=1)]), 11
    gated = quest('LOST_CITY', 83, 82, 3, [147, 0, 1, 6], hasRequirements=False)
    open_ = quest('RUNE_MYSTERIES', 27, 26, 1, [63, 0, 1, 6], hasRequirements=True)
    yield case([gated, open_, DORIC], [op('api_start', quest='LOST_CITY'), op('api_start', quest='RUNE_MYSTERIES'),
                                       op('api_start', quest='DORICS_QUEST'), op('api_start', quest='SHEEP_SHEARER')]), 1
    yield case([DORIC], [op('api_finish', quest='DORICS_QUEST'), op('api_finish', quest='SHEEP_SHEARER')]), 0
    # hasRequirement over registered and unregistered quests, the two-unmet message and its absence.
    levels = {0: 20, 14: 10, 12: 31, 8: 36}
    for target, message in [('COOKS_ASSISTANT', True), ('LOST_CITY', True), ('HEROES_QUEST', True), ('HEROES_QUEST', False),
                            ('MYTHS_OF_THE_WHITE_LANDS', True), ('DRAGON_SLAYER', True), ('NATURE_SPIRIT', True), ('BIOHAZARD', True)]:
        sweep = 0 if target in ('HEROES_QUEST', 'BIOHAZARD') and message else None
        yield case([cooks(), quest('PLAGUE_CITY', 98, 97, 1, [165, 0, 1, 29]), DORIC],
                   [op('api_has_req', quest=target, message=message)], [player(stages=[(15, 10)], points=1, levels=levels)]), sweep
    yield case([cooks(), DORIC], [op('api_has_quest_req', req=['quest', 'COOK_ASSIST', 10], message=True),
                                  op('api_has_quest_req', req=['quest', 'COOK_ASSIST', 100], message=True),
                                  op('api_has_quest_req', req=['quest', 'TEARS_OF_GUTHIX', 100], message=True)],
               [player(stages=[(15, 10)], points=50, levels={11: 49, 12: 20, 14: 20})]), 1
    yield case([cooks()], [op('api_has_req', quest='COOKS_ASSISTANT', message=True)], [player(stages=[(15, 100)], points=1)]), None


def tab_cases():
    levels = {0: 40, 14: 52, 12: 40, 8: 36, 6: 60, 13: 40, 7: 70, 10: 60, 15: 30}
    for button, regs, stages in [(14, [], []), (14, [cooks()], [(15, 10)]), (74, [], []), (12, [], []), (999, [], []),
                                 (101, [], []), (31, [], []), (82, [quest('LOST_CITY', 83, 82, 3, [147, 0, 1, 6])], [(83, 100)]),
                                 (119, [], []), (24, [quest('THE_RESTLESS_GHOST', 25, 24, 1, [107, 0, 4, 5])], [(25, 100)])]:
        sweep = 0 if button == 74 and not regs else None
        yield case(regs + [DORIC], [op('show_requirements', button=button)], [player(stages=stages, points=3, levels=levels)]), sweep
    # Enough quest points and skills: "Congratulations".
    yield case([DORIC], [op('show_requirements', button=82)], [player(points=50, levels={12: 31, 8: 36})]), None


def command_cases():
    regs = [DORIC, SHEEP, cooks(), TEARS]
    others = [player('admin', stages=[(17, 100), (28, 5)], points=1), player('Zezima', stages=[(17, 50), (28, 100)], points=1)]
    yield case(regs, [op('command', lambda_=1, args=['allquest'])], others), 0
    yield case(regs, [op('command', lambda_=2, args=['quest']), op('command', lambda_=2, args=['quest', 'sheep']),
                      op('command', lambda_=2, args=['quest', 'no', 'match']), op('command', lambda_=2, args=['quest', '-P']),
                      op('command', lambda_=2, args=['quest', '-p', 'nobody']), op('command', lambda_=2, args=['quest', '-p', 'Zezima']),
                      op('command', lambda_=2, args=['quest', '-p', 'Zezima', 'DORIC', "'s"]), op('command', lambda_=2, args=['quest', ' '])],
               others, online=['Zezima', 'admin']), 5
    resettable = quest('SHEEP_SHEARER', 28, 27, 1, [179, 0, 20, 21], reset=True, updateVarps=True)
    yield case([DORIC, resettable], [
        op('command', lambda_=3, args=['setqueststage']), op('command', lambda_=3, args=['setqueststage', '17']),
        op('command', lambda_=3, args=['setqueststage', 'x', '5']), op('command', lambda_=3, args=['setqueststage', '17', 'y']),
        op('command', lambda_=3, args=['setqueststage', '99', '5']), op('command', lambda_=3, args=['setqueststage', '28', '0']),
        op('command', lambda_=3, args=['setqueststage', '17', '7']), op('command', lambda_=3, args=['setqueststage', '+17', '-1'])],
        [player(stages=[(17, 100), (28, 5)])]), 5
    yield case(regs, [op('command', lambda_=4, args=['quests'])], [player(stages=[(17, 100), (15, 100)])]), None
    names = ['DEMON_SLAYER', 'DRAGON_SLAYER', 'IMP_CATCHER', 'THE_KNIGHTS_SWORD', 'PRINCE_ALI_RESCUE', 'SHIELD_OF_ARRAV', 'VAMPIRE_SLAYER',
             'ANIMAL_MAGNETISM', 'BIOHAZARD', 'CABIN_FEVER', 'CLOCK_TOWER', 'CONTACT', 'DEATH_PLATEAU', 'DESERT_TREASURE', 'DRUIDIC_RITUAL',
             'DWARF_CANNON', 'EADGARS_RUSE', 'ELEMENTAL_WORKSHOP_I', 'FAMILY_CREST', 'FIGHT_ARENA', 'FISHING_CONTEST', 'GERTRUDES_CAT',
             'HAZEEL_CULT', 'HEROES_QUEST', 'HOLY_GRAIL', 'JUNGLE_POTION', 'LEGENDS_QUEST', 'LOST_CITY', 'MERLINS_CRYSTAL', 'MONKS_FRIEND',
             'MURDER_MYSTERY', 'NATURE_SPIRIT', 'OBSERVATORY_QUEST', 'PLAGUE_CITY', 'PRIEST_IN_PERIL', 'RAG_AND_BONE_MAN', 'REGICIDE',
             'ROVING_ELVES', 'SCORPION_CATCHER', 'SEA_SLUG', 'SHEEP_HERDER', 'SHILO_VILLAGE', 'TEMPLE_OF_IKOV', 'THE_DIG_SITE',
             'THE_GOLEM', 'THE_GRAND_TREE', 'THE_TOURIST_TRAP', 'TREE_GNOME_VILLAGE', 'TRIBAL_TOTEM', 'TROLL_STRONGHOLD',
             'UNDERGROUND_PASS', 'WATERFALL_QUEST', 'WITCHS_HOUSE', 'ZOGRE_FLESH_EATERS', 'HAUNTED_MINE', 'HORROR_FROM_THE_DEEP',
             'MOUNTAIN_DAUGHTER', 'ONE_SMALL_FAVOUR', 'RECRUITMENT_DRIVE', 'THE_FREMENNIK_TRIALS', 'TROLL_ROMANCE', 'WANTED',
             'WHAT_LIES_BELOW', 'WOLF_WHISTLE', 'TEARS_OF_GUTHIX', 'THE_LOST_TRIBE', 'THE_FEUD', 'THE_GIANT_DWARF', 'SPIRITS_OF_THE_ELID',
             'SHADES_OF_MORTTON', 'ROYAL_TROUBLE', 'RUM_DEAL', 'RATCATCHERS', 'SWAN_SONG', 'MAKING_HISTORY', 'LUNAR_DIPLOMACY',
             'KINGS_RANSOM', 'GRIM_TALES', 'GHOSTS_AHOY', 'FORGETTABLE_TALE', 'ENAKHRAS_LAMENT', 'EAGLES_PEAK', 'DREAM_MENTOR',
             'DEVIOUS_MINDS', 'COLD_WAR', 'BETWEEN_A_ROCK', 'A_SOULS_BANE', 'A_TAIL_OF_TWO_CATS', 'ALL_FIRED_UP', 'ANOTHER_SLICE_OF_HAM',
             'BACK_TO_MY_ROOTS', 'BIG_CHOMPY_BIRD_HUNTING', 'CATAPULT_CONSTRUCTION', 'DEALING_WITH_SCABARAS', 'DEFENDER_OF_VARROCK',
             'ELEMENTAL_WORKSHOP_II', 'ENLIGHTENED_JOURNEY', 'FAIRYTALE_I_GROWING_PAINS', 'FAIRYTALE_II_CURE_A_QUEEN']
    many = [quest(name, i, i, 1, [100 + i, 0, 1, 2]) for i, name in enumerate(names, start=40)]
    yield case(many, [op('command', lambda_=2, args=['quest'])]), None


def scan_cases():
    broken = quest('WATCHTOWER', 131, 130, 4, [212, 0, 1, 13], when='none', newInstance='broken constructor')
    fine = quest('MONKS_FRIEND', 89, 88, 1, [30, 0, 1, 80], when='none')
    yield case([DORIC, broken, fine], [op('scan', quest='WATCHTOWER'), op('scan', quest='MONKS_FRIEND'),
                                       op('get_quest', quest='WATCHTOWER'), op('get_quest', quest='MONKS_FRIEND'),
                                       op('repo_get_stage', quest='MONKS_FRIEND')]), 0
    yield case([DORIC, quest('WATCHTOWER', 131, 130, 4, [212, 0, 1, 13], when='scan', newInstance='x')],
               [op('get_quest', quest='WATCHTOWER'), op('available_points')]), None


def cooks_cases():
    for stage, inventory, attributes, sweep in [
            (0, None, None, None), (5, None, None, None), (10, None, None, None), (10, {1927: 1, 1933: 2, 1944: 1}, None, 0),
            (40, {1933: 1}, {'cooks_assistant:milk_submitted': True}, None),
            (40, None, {'cooks_assistant:milk_submitted': True, 'cooks_assistant:flour_submitted': True,
                        'cooks_assistant:egg_submitted': True}, None),
            (40, None, {'cooks_assistant:all_submitted': True}, None), (99, {1944: 1}, None, None), (100, None, None, None),
            (250, None, None, None)]:
        yield case([cooks(), DORIC], [op('draw_journal', quest='COOKS_ASSISTANT', stage=-7)],
                   [player(stages=[(15, stage)], inventory=inventory, attributes=attributes)]), sweep
    yield case([cooks(), DORIC], [op('finish', quest='COOKS_ASSISTANT'), op('close_reward'), op('finish', quest='COOKS_ASSISTANT')],
               [player(stages=[(15, 30)], points=0)]), 0
    yield case([cooks(when='none'), DORIC], [op('finish', quest='COOKS_ASSISTANT'), op('draw_journal', quest='COOKS_ASSISTANT', stage=0)]), None
    yield case([cooks(), DORIC], [op('start', quest='COOKS_ASSISTANT'), op('draw_journal', quest='COOKS_ASSISTANT', stage=10),
                                  op('get_config', quest='COOKS_ASSISTANT', stage=10), op('to_string', quest='COOKS_ASSISTANT')]), None


def rune_cases():
    # RuneMysteries (the unchanged class): the journal at every stage it draws and between them (each block reads
    # getStage again; the last tests the stage argument, so stage 100 with another argument draws no ending), the
    # finish with its reward texts and the talisman, and the start.
    for stage, argument, sweep in [(0, 0, 0), (5, 5, None), (10, 10, 0), (20, 20, None), (30, 30, None), (40, 40, None),
                                   (50, 50, 0), (100, 100, 0), (100, 50, None), (50, 100, None), (99, 99, None)]:
        yield case([rune(), DORIC], [op('draw_journal', quest='RUNE_MYSTERIES', stage=argument)],
                   [player(stages=[(27, stage)])]), sweep
    yield case([rune(), DORIC], [op('finish', quest='RUNE_MYSTERIES'), op('close_reward'), op('draw_journal', quest='RUNE_MYSTERIES', stage=100)],
               [player(stages=[(27, 50)], points=1)]), 0
    yield case([rune(), DORIC], [op('start', quest='RUNE_MYSTERIES'), op('draw_journal', quest='RUNE_MYSTERIES', stage=10),
                                 op('get_config', quest='RUNE_MYSTERIES', stage=10), op('to_string', quest='RUNE_MYSTERIES')]), 0


def wolf_cases():
    # WolfWhistle (the unchanged class): the journal draws from the stage argument only (getStage is never read), so
    # each case sets the saved stage and the argument alike; its middle blocks read the inventory (inInventory), the
    # "has-key" attribute and the Summoning levels (getLevel, then getStaticLevel). The finish with the reward screen,
    # the experience, the charms (added, or not: room false), the attribute, the varbit, the tab (getConfig reads varp
    # 1178) and the info bars; getConfig for every branch of varp 1178.
    W, KEY, POUCH, HOWL, BONES = 146, 12528, 12047, 12425, 2859
    journal = [
        (0, None, None, None, 0), (5, None, None, None, None), (10, None, None, None, 0), (20, None, None, None, None),
        (30, None, None, None, 0), (30, {BONES: 2}, None, None, None), (40, None, None, None, 0),
        (40, {KEY: 1}, None, None, 0), (40, None, {'has-key': True}, None, 0), (40, {POUCH: 1}, None, None, None),
        (40, {HOWL: 1}, {'has-key': True}, None, None), (40, {POUCH: 2}, None, None, None),
        (40, {BONES: 2, 12155: 2, 12158: 2, 12183: 14}, {'has-key': True}, None, 0),
        (45, {KEY: 1, POUCH: 2}, None, None, None), (50, None, None, None, 0), (50, {POUCH: 1, HOWL: 5}, None, None, None),
        (60, None, None, ({23: 1}, {23: 2}), 0), (60, None, None, ({23: 2}, {23: 2}), 0), (60, None, None, ({23: 3}, {23: 2}), None),
        (99, None, None, ({23: 1}, {23: 1}), None), (100, None, None, ({23: 1}, {23: 5}), 0)]
    for stage, inventory, attributes, levels, sweep in journal:
        dynamic, static = levels or (None, None)
        yield case([wolf(), DORIC], [op('draw_journal', quest='WOLF_WHISTLE', stage=stage)],
                   [player(stages=[(W, stage)], inventory=inventory, attributes=attributes, dynamic=dynamic, levels=static)]), sweep
    for room, varp, sweep in [(True, None, 0), (False, 4101, 0), (True, 2048, None)]:
        yield case([wolf(), DORIC], [op('finish', quest='WOLF_WHISTLE'), op('close_reward'), op('draw_journal', quest='WOLF_WHISTLE', stage=100)],
                   [player(stages=[(W, 60)], points=3, room=room, varps={1178: varp} if varp is not None else None,
                           dynamic={23: 1}, levels={23: 1})]), sweep
    for stage, varp in [(0, 0), (0, 4101), (-3, 4101), (10, 0), (10, 4096), (10, 4101), (50, 2048), (100, 0), (100, 5),
                        (100, 4101), (100, 2048), (100, 28893), (150, 5)]:
        yield case([wolf(), DORIC], [op('get_config', quest='WOLF_WHISTLE', stage=stage)],
                   [player(stages=[(W, stage)], varps={1178: varp} if varp else None)]), None
    yield case([wolf(), DORIC], [op('start', quest='WOLF_WHISTLE'), op('draw_journal', quest='WOLF_WHISTLE', stage=10),
                                 op('get_config', quest='WOLF_WHISTLE', stage=10), op('to_string', quest='WOLF_WHISTLE')]), 0


def druidic_cases():
    # DruidicRitual (the unchanged class): the journal (getQuestStage and getStage read it; the argument only reaches
    # the base body) at every stage band, with a different argument; the finish with its reward lines, the Herblore
    # experience and the chatbox closed; the reward screen's close event queueing Kaqemeex's lesson (queueScript) and
    # that script run (the player's location, NPC.create, openDialogue, stopExecuting); the start and the config.
    D = 48
    for stage, argument, sweep in [(0, 0, 0), (5, 5, None), (10, 10, 0), (15, 0, None), (20, 20, 0), (50, 20, None),
                                   (99, 99, 0), (100, 100, 0), (100, 7, None), (150, 150, None)]:
        yield case([druidic(), DORIC], [op('draw_journal', quest='DRUIDIC_RITUAL', stage=argument)],
                   [player(stages=[(D, stage)])]), sweep
    yield case([druidic(), DORIC], [op('finish', quest='DRUIDIC_RITUAL'), op('close_reward'), op('run_queued', stage=0),
                                    op('draw_journal', quest='DRUIDIC_RITUAL', stage=100)],
               [player(stages=[(D, 99)], points=2, location=(2925, 3486, 0))]), 0
    yield case([druidic(), DORIC], [op('finish', quest='DRUIDIC_RITUAL'), op('close_reward'), op('run_queued', stage=0)],
               [player(stages=[(D, 99)])]), 2
    yield case([druidic(), DORIC], [op('finish', quest='DRUIDIC_RITUAL'), op('close_reward')],
               [player(stages=[(D, 99)])]), 1
    yield case([druidic(), DORIC], [op('finish', quest='DRUIDIC_RITUAL'), op('finish', quest='DRUIDIC_RITUAL')],
               [player(stages=[(D, 99)])]), None
    yield case([druidic(), DORIC], [op('start', quest='DRUIDIC_RITUAL'), op('draw_journal', quest='DRUIDIC_RITUAL', stage=10),
                                    op('set_stage', quest='DRUIDIC_RITUAL', stage=20),
                                    op('get_config', quest='DRUIDIC_RITUAL', stage=20), op('to_string', quest='DRUIDIC_RITUAL')]), 0


def deathplateau_cases():
    # DeathPlateau (the unchanged class): the journal (getStage and the repository's getStage read it; the argument
    # only reaches the base body) at every stage band, with a different argument, and at 21 with each of Tenzing's
    # item attributes (ContentAPI getAttribute: the entity's getAttribute); the finish with its reward lines, the claws
    # (addItemOrDrop) and the Attack experience; the start and the config.
    D = 44
    bands = [(0, 0, 0), (1, 1, None), (5, 0, 0), (9, 9, None), (10, 10, 0), (11, 11, None), (12, 12, None),
             (13, 13, 0), (14, 14, None), (15, 15, 0), (16, 16, 0), (17, 17, None), (18, 18, None), (19, 19, 0),
             (20, 20, 0), (21, 21, 0), (22, 22, 0), (23, 23, None), (24, 24, 0), (25, 25, None), (26, 26, 0),
             (27, 27, None), (29, 29, None), (30, 30, 0), (40, 40, None), (41, 41, 0), (99, 99, None), (100, 100, 0),
             (100, 3, None), (101, 101, None), (150, 150, None), (-1, -1, None)]
    for stage, argument, sweep in bands:
        yield case([deathplateau(), DORIC], [op('draw_journal', quest='DEATH_PLATEAU', stage=argument)],
                   [player(stages=[(D, stage)])]), sweep
    for attributes in [{'deathplateau:bread': True}, {'deathplateau:trout': True},
                       {'deathplateau:boots': True, 'deathplateau:bread': True, 'deathplateau:trout': True}]:
        yield case([deathplateau(), DORIC], [op('draw_journal', quest='DEATH_PLATEAU', stage=21)],
                   [player(stages=[(D, 21)], attributes=attributes)]), None
    yield case([deathplateau(), DORIC], [op('finish', quest='DEATH_PLATEAU'), op('close_reward'),
                                         op('draw_journal', quest='DEATH_PLATEAU', stage=100)],
               [player(stages=[(D, 26)], points=2)]), 0
    yield case([deathplateau(), DORIC], [op('finish', quest='DEATH_PLATEAU'), op('finish', quest='DEATH_PLATEAU')],
               [player(stages=[(D, 24)])]), None
    yield case([deathplateau(), DORIC], [op('start', quest='DEATH_PLATEAU'), op('draw_journal', quest='DEATH_PLATEAU', stage=1),
                                         op('set_stage', quest='DEATH_PLATEAU', stage=5),
                                         op('get_config', quest='DEATH_PLATEAU', stage=5), op('get_config', quest='DEATH_PLATEAU', stage=100),
                                         op('to_string', quest='DEATH_PLATEAU')]), 0


def priest_cases():
    # PriestInPeril (the unchanged class): the journal draws from the stage argument (switch (stage)), so each case
    # sets the saved stage and the argument alike, plus arguments with no case and one that differs from the stage;
    # stage 18 reads the essence still owed from the GameAttributes object (50 when unset, or the case's). The finish
    # with its reward lines, the attributes removed, the Wolfbane dagger added (or, with no room, dropped where the
    # player stands), the Prayer experience and the dagger's model; the start and the config.
    P = 99
    for stage, argument, attributes, sweep in [
            (0, 0, None, 0), (10, 10, None, 0), (11, 11, None, 0), (12, 12, None, None), (13, 13, None, 0),
            (14, 14, None, None), (15, 15, None, 0), (16, 16, None, None), (17, 17, None, 0), (18, 18, None, 0),
            (18, 18, {'priest-in-peril:rune': 23}, 0), (18, 18, {'priest-in-peril:rune': 0}, None), (100, 100, None, 0),
            (5, 5, None, None), (19, 19, None, None), (99, 99, None, None), (100, 18, None, None), (18, 100, None, None),
            (150, 150, None, None)]:
        yield case([priest(), DORIC], [op('draw_journal', quest='PRIEST_IN_PERIL', stage=argument)],
                   [player(stages=[(P, stage)], attributes=attributes)]), sweep
    for room, attributes, sweep in [(True, None, 0), (False, {'priest-in-peril:rune': 0}, 0), (True, {'priest_in_peril:key': True}, None)]:
        yield case([priest(), DORIC], [op('finish', quest='PRIEST_IN_PERIL'), op('close_reward'),
                                       op('draw_journal', quest='PRIEST_IN_PERIL', stage=100)],
                   [player(stages=[(P, 18)], points=3, room=room, attributes=attributes, location=(3423, 9890, 0))]), sweep
    yield case([priest(), DORIC], [op('finish', quest='PRIEST_IN_PERIL'), op('finish', quest='PRIEST_IN_PERIL')],
               [player(stages=[(P, 18)])]), None
    yield case([priest(), DORIC], [op('start', quest='PRIEST_IN_PERIL'), op('draw_journal', quest='PRIEST_IN_PERIL', stage=10),
                                   op('set_stage', quest='PRIEST_IN_PERIL', stage=13),
                                   op('get_config', quest='PRIEST_IN_PERIL', stage=13), op('to_string', quest='PRIEST_IN_PERIL')]), 0


def prince_cases():
    # PrinceAliRescue (the unchanged class): newInstance through the scan (definePlugins of its four plugins), the
    # journal of each stage argument (a switch on the argument: the saved stage only reaches the base body), with the
    # four items held or not (containsItem) at 20 and 30 and the "guard-drunk" attribute at 40; the finish with its
    # message, reward texts, the coins' model, the coins added or dropped (room false) and the attribute removed.
    P = 24
    ITEMS = {954: 1, 2424: 1, 1013: 1, 2419: 1}
    yield case([prince(when='none'), DORIC], [op('scan', quest='PRINCE_ALI_RESCUE'), op('get_quest', quest='PRINCE_ALI_RESCUE'),
                                             op('draw_journal', quest='PRINCE_ALI_RESCUE', stage=0)]), 0
    for stage, argument, inventory, attributes, sweep in [
            (0, 0, None, None, 0), (5, 5, None, None, None), (10, 10, None, None, 0), (20, 20, None, None, 0),
            (20, 20, ITEMS, None, 0), (20, 20, {954: 1, 1013: 1}, None, None), (30, 30, None, None, 0),
            (30, 30, ITEMS, None, None), (40, 40, None, None, 0), (40, 40, None, {'guard-drunk': True}, 0),
            (50, 50, None, None, 0), (60, 60, None, None, 0), (100, 100, None, None, 0), (100, 60, None, None, None),
            (60, 100, None, None, None), (100, 7, None, None, None)]:
        yield case([prince(), DORIC], [op('draw_journal', quest='PRINCE_ALI_RESCUE', stage=argument)],
                   [player(stages=[(P, stage)], inventory=inventory, attributes=attributes)]), sweep
    for room, sweep in [(True, 0), (False, 0)]:
        yield case([prince(), DORIC], [op('finish', quest='PRINCE_ALI_RESCUE'), op('close_reward'),
                                      op('draw_journal', quest='PRINCE_ALI_RESCUE', stage=100)],
                   [player(stages=[(P, 60)], points=2, room=room, attributes={'guard-drunk': True})]), sweep
    yield case([prince(), DORIC], [op('finish', quest='PRINCE_ALI_RESCUE'), op('finish', quest='PRINCE_ALI_RESCUE')],
               [player(stages=[(P, 60)])]), None
    yield case([prince(), DORIC], [op('start', quest='PRINCE_ALI_RESCUE'), op('draw_journal', quest='PRINCE_ALI_RESCUE', stage=10),
                                   op('set_stage', quest='PRINCE_ALI_RESCUE', stage=20),
                                   op('get_config', quest='PRINCE_ALI_RESCUE', stage=20), op('get_config', quest='PRINCE_ALI_RESCUE', stage=100),
                                   op('to_string', quest='PRINCE_ALI_RESCUE')]), 0


def dragon_cases():
    # DragonSlayer (the unchanged class): the journal (its blocks read getStage again; the argument only reaches the base
    # body) at every stage with each branch's inputs: the 32 quest points of stage 0; at 20 each map piece and the shield
    # in the inventory, the bank or neither, the ship bought and repaired or not; at 40 the "demon-slayer:memorize"
    # attribute and Elvarg's head. The finish (the reward lines, the head's model, the Strength and Defence experience,
    # the two hooks removed) and its reward screen's close; setStage at 20 (the two hooks added) and at another stage;
    # login at 20 and another stage; the scan (newInstance defining its eighteen plugins); the start and the config.
    D = 18
    MAZE, WORM, MAGIC, SHIELD, HEAD = 1535, 1536, 1537, 1540, 11279
    j = lambda stage: op('draw_journal', quest='DRAGON_SLAYER', stage=stage)
    yield case([dragon(), DORIC], [j(0)], [player(stages=[(D, 0)], points=31)]), 0
    yield case([dragon(), DORIC], [j(0)], [player(stages=[(D, 0)], points=32)]), None
    for stage in [5, 10, 15, 30, 35, 99, 100, 150]:
        yield case([dragon(), DORIC], [j(stage)], [player(stages=[(D, stage)], points=40)]), 0 if stage in (10, 15, 30, 100) else None
    yield case([dragon(), DORIC], [j(20)], [player(stages=[(D, 20)])]), 0
    yield case([dragon(), DORIC], [j(7)], [player(stages=[(D, 20)], inventory={MAZE: 1, WORM: 1, MAGIC: 1, SHIELD: 1}, ds=['ship'])]), 0
    yield case([dragon(), DORIC], [j(20)], [player(stages=[(D, 20)], bank={MAZE: 1, WORM: 1, MAGIC: 1, SHIELD: 1}, ds=['ship', 'repaired'])]), 0
    yield case([dragon(), DORIC], [j(20)], [player(stages=[(D, 20)], inventory={MAGIC: 1}, bank={WORM: 2}, ds=['repaired'])]), None
    for attrs, inventory in [(None, None), (None, {HEAD: 1}), ({'demon-slayer:memorize': True}, None),
                             ({'demon-slayer:memorize': True}, {HEAD: 3})]:
        yield case([dragon(), DORIC], [j(40)], [player(stages=[(D, 40)], attributes=attrs, inventory=inventory)]), 0
    finish = [op('finish', quest='DRAGON_SLAYER'), op('close_reward'), j(100)]
    yield case([dragon(), DORIC], finish, [player(stages=[(D, 40)], points=33)]), 0
    yield case([dragon(), DORIC], finish[:2], [player(stages=[(D, 40)])]), 1
    yield case([dragon(), DORIC], [op('finish', quest='DRAGON_SLAYER'), op('finish', quest='DRAGON_SLAYER')], [player(stages=[(D, 40)])]), None
    yield case([dragon(), DORIC], [op('start', quest='DRAGON_SLAYER'), j(10), op('set_stage', quest='DRAGON_SLAYER', stage=15),
                                   op('set_stage', quest='DRAGON_SLAYER', stage=20), op('set_stage', quest='DRAGON_SLAYER', stage=20),
                                   op('get_config', quest='DRAGON_SLAYER', stage=20), op('to_string', quest='DRAGON_SLAYER')],
               [player(points=32)]), 3
    yield case([dragon(), DORIC], [op('set_stage', quest='DRAGON_SLAYER', stage=20)], [player(stages=[(D, 30)])]), 0
    for stage in [0, 20, 30]:
        yield case([dragon(), DORIC], [op('login', quest='DRAGON_SLAYER')], [player(stages=[(D, stage)])]), 0 if stage == 20 else None
    yield case([dragon('scan'), DORIC], [op('get_quest', quest='DRAGON_SLAYER')]), None
    yield case([dragon('none'), DORIC], [op('scan', quest='DRAGON_SLAYER'), op('get_quest', quest='DRAGON_SLAYER')]), 0
    for stage in [0, 1, 9, 10, 11, 100]:
        yield case([dragon(), DORIC], [op('get_config', quest='DRAGON_SLAYER', stage=stage)]), None


def lost_cases():
    # LostCity (the unchanged class): the journal draws from the stage argument (when (stage)); stage 0 reads the
    # Crafting and Woodcutting levels (hasLevel: the static level; Woodcutting against 35 while the text says 36);
    # stage 21 asks Player.hasItem for a Dramen staff (the inventory, then the bank, then the equipment). The finish with
    # the staff's model, its reward lines and the tab synced again; setStage hooking DramenTreeHook at 20 and below and
    # unhooking it at 21; the login listener hooking it at 20 and below; the start (the repository's setStage: no hook).
    L = 83
    C, W = 12, 8
    for stage, argument, levels, held, sweep in [
            (0, 0, None, {}, 0), (0, 0, {C: 31, W: 35}, {}, 0), (0, 0, {C: 30, W: 36}, {}, None), (0, 0, {C: 99, W: 34}, {}, None),
            (10, 10, None, {}, 0), (20, 20, None, {}, 0), (21, 21, None, {}, 0), (21, 21, None, {'inventory': {772: 1}}, 0),
            (21, 21, None, {'bank': {772: 1}}, 0), (21, 21, None, {'equipment': {772: 1}}, 0),
            (21, 21, None, {'inventory': {771: 1}}, None), (100, 100, None, {}, 0), (5, 5, None, {}, None), (22, 22, None, {}, None),
            (99, 99, None, {}, None), (100, 21, None, {}, None), (21, 100, None, {}, None), (150, 150, None, {}, None)]:
        yield case([lost(), DORIC], [op('draw_journal', quest='LOST_CITY', stage=argument)],
                   [player(stages=[(L, stage)], levels=levels, **held)]), sweep
    yield case([lost(), DORIC], [op('finish', quest='LOST_CITY'), op('close_reward'), op('draw_journal', quest='LOST_CITY', stage=100)],
               [player(stages=[(L, 21)], points=4)]), 0
    yield case([lost(), DORIC], [op('finish', quest='LOST_CITY'), op('finish', quest='LOST_CITY')], [player(stages=[(L, 21)])]), None
    for stage, sweep in [(0, 0), (10, None), (20, 0), (21, 0), (22, 0), (100, None)]:
        yield case([lost(), DORIC], [op('set_stage', quest='LOST_CITY', stage=stage)], [player(stages=[(L, 0)])]), sweep
    yield case([lost(), DORIC], [op('set_stage', quest='LOST_CITY', stage=21)], [player(stages=[(L, 50)])]), None
    for stage, sweep in [(0, 0), (10, None), (20, 0), (21, 0), (100, None)]:
        yield case([lost(), DORIC], [op('login', quest='LOST_CITY')], [player(stages=[(L, stage)])]), sweep
    yield case([lost(), DORIC], [op('login', quest='LOST_CITY')], [player()]), None
    yield case([lost(), DORIC], [op('start', quest='LOST_CITY'), op('draw_journal', quest='LOST_CITY', stage=10),
                                 op('set_stage', quest='LOST_CITY', stage=20), op('set_stage', quest='LOST_CITY', stage=21),
                                 op('get_config', quest='LOST_CITY', stage=21), op('to_string', quest='LOST_CITY')]), 0
    yield case([lost(when='scan'), DORIC], [op('get_quest', quest='LOST_CITY'), op('draw_journal', quest='LOST_CITY', stage=20)]), None
    yield case([lost(), DORIC], [op('has_requirements', quest='LOST_CITY'), op('get_config', quest='LOST_CITY', stage=6)]), None


def plague_cases():
    # PlagueCity (the unchanged class): the journal at every stage band (its blocks read the argument, struck once the
    # next band is reached; the last line drawn without advancing the counter), the finish (the gas mask's model, the
    # reward lines, the Mining experience, the scroll added or dropped, the two saved attributes removed) and its
    # reward screen's close, the start and the config.
    P = 98
    j = lambda stage: op('draw_journal', quest='PLAGUE_CITY', stage=stage)
    for stage in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 98, 99, 100, 101, -1]:
        yield case([plague(), DORIC], [j(stage)], [player(stages=[(P, stage)])]), 0 if stage in (0, 100) else None
    yield case([plague(), DORIC], [j(16)], [player(stages=[(P, 4)])]), None
    for room, sweep in [(True, 0), (False, 0)]:
        yield case([plague(), DORIC], [op('finish', quest='PLAGUE_CITY'), op('close_reward'), j(100)],
                   [player(stages=[(P, 99)], points=3, room=room, attributes={'elena:dig': True, 'elena:bucket': 2})]), sweep
    yield case([plague(), DORIC], [op('finish', quest='PLAGUE_CITY'), op('finish', quest='PLAGUE_CITY')],
               [player(stages=[(P, 99)])]), None
    yield case([plague(), DORIC], [op('start', quest='PLAGUE_CITY'), j(1), op('set_stage', quest='PLAGUE_CITY', stage=7),
                                   op('get_config', quest='PLAGUE_CITY', stage=7), op('get_config', quest='PLAGUE_CITY', stage=100),
                                   op('to_string', quest='PLAGUE_CITY')]), 0


def fremennik_cases():
    # FremennikTrials (the unchanged class, declared in core.game.content.quest.fremtrials): the journal before it starts
    # (questRepository.getStage == 0, whatever the argument) with the three skill levels met, unmet and at the edge; while
    # it runs (any argument but 100) with no votes, one vote ("1 vote"), some and all seven councillors' vote attributes;
    # at an argument of 100 once started, with the Fremennik name saved or not. The finish (the helm's model, the five
    # reward lines, the ten skills' experience, syncronizeTab) and its reward screen's close; the start and the config.
    F = 64
    WC, CRAFT, FLETCH = 8, 12, 9
    j = lambda stage: op('draw_journal', quest='THE_FREMENNIK_TRIALS', stage=stage)
    votes = ['manni', 'swensen', 'sigli', 'olaf', 'thorvald', 'sigmund', 'peer']
    for levels, sweep in [(None, 0), ({WC: 40, CRAFT: 40, FLETCH: 25}, 0), ({WC: 39, CRAFT: 40, FLETCH: 24}, None),
                          ({WC: 99, CRAFT: 1, FLETCH: 99}, None)]:
        yield case([fremennik(), DORIC], [j(0)], [player(stages=[(F, 0)], levels=levels)]), sweep
    yield case([fremennik(), DORIC], [j(100)], [player(stages=[(F, 0)])]), None
    for stage, argument, attributes, sweep in [
            (1, 1, None, 0), (1, 1, {'fremtrials:votes': 1, 'fremtrials:manni-vote': True}, 0),
            (1, 7, {'fremtrials:votes': 3, 'fremtrials:olaf-vote': True, 'fremtrials:peer-vote': True,
                    'fremtrials:sigli-vote': False}, None),
            (1, 1, dict({f'fremtrials:{v}-vote': True for v in votes}, **{'fremtrials:votes': 7}), 0),
            (100, 5, {'fremtrials:votes': 2}, None), (1, 1, {'fremtrials:votes': -1}, None),
            (1, 100, {'fremennikname': 'Thorvald'}, 0), (100, 100, None, 0), (100, 100, {'fremennikname': 'Sigkal'}, 0),
            (5, 100, {'fremennikname': 'Dokrar', 'fremtrials:votes': 7}, None)]:
        yield case([fremennik(), DORIC], [j(argument)], [player(stages=[(F, stage)], attributes=attributes)]), sweep
    finish = [op('finish', quest='THE_FREMENNIK_TRIALS'), op('close_reward'), j(100)]
    yield case([fremennik(), DORIC], finish, [player(stages=[(F, 1)], points=12, attributes={'fremennikname': 'Ralvald'})]), 0
    yield case([fremennik(), DORIC], finish[:2], [player(stages=[(F, 1)])]), 1
    yield case([fremennik(), DORIC], [op('finish', quest='THE_FREMENNIK_TRIALS'), op('finish', quest='THE_FREMENNIK_TRIALS')],
               [player(stages=[(F, 1)])]), None
    yield case([fremennik(), DORIC], [op('start', quest='THE_FREMENNIK_TRIALS'), j(1),
                                      op('get_config', quest='THE_FREMENNIK_TRIALS', stage=1),
                                      op('get_config', quest='THE_FREMENNIK_TRIALS', stage=100),
                                      op('to_string', quest='THE_FREMENNIK_TRIALS')]), 0
    yield case([fremennik('scan'), DORIC], [op('get_quest', quest='THE_FREMENNIK_TRIALS')]), None


def desert_cases():
    # DesertTreasure (the unchanged class): the journal before it starts (the four levels met or not, the six quests
    # registered and complete or not, or unregistered), at every stage (its blocks read the repository's stage, not
    # the argument) with the diamonds' sub-stages at each of their steps, all four at 100, the finish (the staff's
    # model, the reward lines, the Magic experience) and its reward screen's close, reset, setStage (the base body,
    # then updateVarps), updateVarps with the ring worn, the obelisks and the troll kill count, and the config.
    D = 45
    DT = 'DESERT_TREASURE'
    PRE = [quest('THE_DIG_SITE', 47, 46, 2, [131, 0, 1, 9]), quest('THE_TOURIST_TRAP', 123, 122, 2, [197, 0, 1, 30]),
           quest('TEMPLE_OF_IKOV', 121, 120, 1, [26, 0, 1, 80]), priest(),
           quest('WATERFALL_QUEST', 65, 64, 1, [65, 0, 1, 10]), quest('TROLL_STRONGHOLD', 128, 127, 1, [317, 0, 1, 50])]
    DONE = [(47, 100), (123, 100), (121, 100), (99, 100), (65, 100), (128, 100)]
    LEVELS = {18: 10, 11: 50, 6: 50, 17: 53}
    j = lambda stage: op('draw_journal', quest=DT, stage=stage)
    A = lambda name: '/save:quest:deserttreasure-' + name
    yield case([desert(), DORIC], [j(0)], [player(stages=[(D, 0)])]), 0
    yield case([desert()] + PRE, [j(0)], [player(stages=[(D, 0)] + DONE, levels=LEVELS)]), 0
    yield case([desert()] + PRE, [j(0)], [player(stages=[(D, 0), (47, 100), (123, 99), (65, 100)],
                                                 levels={18: 9, 11: 50, 6: 49, 17: 99})]), None
    for stage in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 99, 100, 101]:
        yield case([desert(), DORIC], [j(stage)], [player(stages=[(D, stage)])]), 0 if stage in (1, 9, 100) else None
    yield case([desert(), DORIC], [j(100)], [player(stages=[(D, 5)])]), None
    subs = [('bloodstage', [1, 2, 3, 100, 4]), ('smokestage', [1, 100, 2]), ('icestage', [1, 2, 3, 100, 4]),
            ('shadowstage', [1, 2, 3, 100, 5])]
    for name, values in subs:
        for v in values:
            yield case([desert(), DORIC], [j(9)], [player(stages=[(D, 9)], attributes={A(name): v})]), \
                0 if v in (2, 3) else None
    every = {A('bloodstage'): 100, A('smokestage'): 100, A('icestage'): 100, A('shadowstage'): 100}
    for stage in [9, 10, 11, 100]:
        yield case([desert(), DORIC], [j(stage)], [player(stages=[(D, stage)], attributes=every)]), 0 if stage == 9 else None
    yield case([desert(), DORIC], [j(9)], [player(stages=[(D, 9)], attributes=dict(every, **{A('shadowstage'): 3}))]), None
    yield case([desert(), DORIC], [j(8)], [player(stages=[(D, 8)], attributes=every)]), None
    finish = [op('finish', quest=DT), op('close_reward'), j(100)]
    yield case([desert(), DORIC], finish, [player(stages=[(D, 10)], points=20)]), 0
    yield case([desert(), DORIC], [op('finish', quest=DT), op('finish', quest=DT)], [player(stages=[(D, 10)])]), None
    full = {A('iciclecount'): 4, A('blooddiamondinserted'): 1, A('smokediamondinserted'): 1, A('icediamondinserted'): 0,
            A('shadowdiamondinserted'): 2, A('icestage'): 6, A('bloodstage'): 3}
    for stage in [0, 1, 7, 8, 9, 10, 11, 100]:
        yield case([desert(), DORIC], [op('set_stage', quest=DT, stage=stage)],
                   [player(stages=[(D, 0)], attributes=full if stage in (9, 100) else None,
                           equipment={4657: 1} if stage == 9 else None)]), 0 if stage in (1, 9) else None
    yield case([desert(), DORIC], [op('set_stage', quest=DT, stage=4), op('set_stage', quest=DT, stage=2)],
               [player(stages=[(D, 0)], attributes={A('icestage'): 5})]), None
    yield case([desert(), DORIC], [op('start', quest=DT), j(10), op('get_config', quest=DT, stage=0),
                                   op('get_config', quest=DT, stage=9), op('get_config', quest=DT, stage=100),
                                   op('to_string', quest=DT)]), 0
    yield case([desert(), DORIC], [op('sync_tab')], [player(stages=[(D, 9)], attributes=full, equipment={4657: 1})]), 0
    yield case([desert('scan'), DORIC], [op('get_quest', quest=DT)]), None
    yield case([desert(), DORIC], [op('reset', quest=DT)], [player(stages=[(D, 9)], attributes=full)]), 0
def tribe_cases():
    # LostTribe (the unchanged class): the journal before it starts (the two quests complete or not, each skill level met,
    # unmet and at the edge; Goblin Diplomacy unregistered) and at every stage band (struck once the next band is reached),
    # the finish (the brooch's model, the reward lines, the Mining experience, the ring added or dropped, varp 465) and its
    # reward screen's close, and getConfig at every band (the hole attribute read at 30 to 43 only).
    T, R = 84, 27
    GD = quest('GOBLIN_DIPLOMACY', 20, 19, 5, [])
    j = lambda stage: op('draw_journal', quest='THE_LOST_TRIBE', stage=stage)
    MINE, AGIL, THIEF = 14, 16, 17
    for quests_, stages, levels, sweep in [
            ([tribe(), DORIC], [], None, 0),
            ([tribe(), RUNE, GD], [(R, 6), (20, 6)], {MINE: 17, AGIL: 13, THIEF: 13}, 0),
            ([tribe(), RUNE, GD], [(R, 5), (20, 100)], {MINE: 16, AGIL: 12, THIEF: 12}, None),
            ([tribe(), RUNE, GD], [(R, 1)], {MINE: 99, AGIL: 1, THIEF: 99}, None)]:
        yield case(quests_, [j(0)], [player(stages=stages, dynamic=levels)]), sweep
    for stage in [1, 9, 10, 19, 20, 29, 30, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 99, 100, 101, -1]:
        yield case([tribe(), DORIC], [j(stage)], [player(stages=[(T, stage)])]), 0 if stage in (10, 50, 100) else None
    for room, sweep in [(True, 0), (False, 0)]:
        yield case([tribe(), DORIC], [op('finish', quest='THE_LOST_TRIBE'), op('close_reward'), j(100)],
                   [player(stages=[(T, 50)], points=3, room=room)]), sweep
    yield case([tribe(), DORIC], [op('finish', quest='THE_LOST_TRIBE'), op('finish', quest='THE_LOST_TRIBE')],
               [player(stages=[(T, 50)])]), None
    for hole in (None, True, False, 'yes'):
        attributes = None if hole is None else {'tlt-hole-cleared': hole}
        ops = [op('get_config', quest='THE_LOST_TRIBE', stage=s) for s in
               (-1, 0, 1, 29, 30, 43, 44, 45, 46, 49, 50, 99, 100, 150)]
        yield case([tribe(), DORIC], ops, [player(stages=[(T, 30)], attributes=attributes)]), 4 if hole is True else None
    yield case([tribe(), DORIC], [op('start', quest='THE_LOST_TRIBE'), j(10), op('set_stage', quest='THE_LOST_TRIBE', stage=40),
                                  op('sync_tab'), op('to_string', quest='THE_LOST_TRIBE')]), 0
    yield case([tribe('scan'), DORIC], [op('get_quest', quest='THE_LOST_TRIBE')]), None


def gertrude_cases():
    # GertrudesCat (the unchanged class): the journal draws from the stage argument (switch (stage): 0, 10, 20, 30,
    # 40 and 50 together, 60, 100, any other nothing past the base body); the finish draws the kitten
    # (RandomFunction.random(1555, 1560): RANDOM.nextInt(5)), writes the six reward lines, the Cooking experience, the
    # kitten's model, setStage(100) again (no change), then summons the kitten as a pet, or with a familiar out puts it
    # in the inventory or bank (addItemOrBank), then adds the cake and the stew, each dropped where the player stands
    # when the inventory is full.
    G = 67
    for stage, argument, sweep in [(0, 0, 0), (10, 10, 0), (20, 20, 0), (30, 30, 0), (40, 40, 0), (50, 50, None), (60, 60, 0),
                                   (100, 100, 0), (5, 5, None), (55, 55, None), (99, 99, None), (100, 10, None), (20, 60, None)]:
        yield case([gertrude(), DORIC], [op('draw_journal', quest='GERTRUDES_CAT', stage=argument)],
                   [player(stages=[(G, stage)])]), sweep
    for draw, familiar, room, sweep in [(0, False, None, 0), (4, False, None, None), (2, True, None, 0), (3, False, False, 0),
                                        (1, True, False, None)]:
        p = player(stages=[(G, 60)], points=3, room=room)
        p['draw'] = draw
        if familiar:
            p['familiar'] = True
        yield case([gertrude(), DORIC], [op('finish', quest='GERTRUDES_CAT'), op('close_reward'),
                                         op('draw_journal', quest='GERTRUDES_CAT', stage=100)], [p]), sweep
    yield case([gertrude(), DORIC], [op('finish', quest='GERTRUDES_CAT'), op('finish', quest='GERTRUDES_CAT')],
               [player(stages=[(G, 60)])]), None
    yield case([gertrude(), DORIC], [op('start', quest='GERTRUDES_CAT'), op('draw_journal', quest='GERTRUDES_CAT', stage=10),
                                     op('set_stage', quest='GERTRUDES_CAT', stage=20), op('set_stage', quest='GERTRUDES_CAT', stage=10),
                                     op('get_config', quest='GERTRUDES_CAT', stage=20), op('get_config', quest='GERTRUDES_CAT', stage=100),
                                     op('to_string', quest='GERTRUDES_CAT')]), 0
    yield case([gertrude(when='scan'), DORIC], [op('get_quest', quest='GERTRUDES_CAT'), op('draw_journal', quest='GERTRUDES_CAT', stage=30)]), None
    yield case([gertrude(), DORIC], [op('has_requirements', quest='GERTRUDES_CAT'), op('is_started', quest='GERTRUDES_CAT')],
               [player(stages=[(G, 40)])]), None


def horror_cases():
    # HorrorFromTheDeep (the unchanged class): the journal reads its eight varbits (key, both bridge halves, the
    # door entered, the tar, the light, the lens, the strange wall) before drawing the argument's stage (0 with the
    # two levels met or not, 1 to 3 with every mix of the bridge, the key and the door, the lamp's three parts at 3,
    # 4 and 5 with the wall found or not, 100 with the god books' access or not, others nothing past the base body);
    # the finish (the title, the casket's model, the reward lines, the three skills' experience, the baby's attribute
    # removed) and its reward screen's close; reset (the three attributes, varp 351); updateVarps through the tab's
    # synchronisation and setQuestStage at each stage (10 from 10); the config.
    H = 77
    HQ = 'HORROR_FROM_THE_DEEP'
    j = lambda stage: op('draw_journal', quest=HQ, stage=stage)

    def p(stage, varbits=None, **kw):
        out = player(stages=[(H, stage)], **kw)
        if varbits:
            out['varbits'] = {str(k): v for k, v in varbits.items()}
        return out
    yield case([horror(), DORIC], [j(0)], [p(0)]), 0
    yield case([horror(), DORIC], [j(0)], [p(0, levels={16: 35, 6: 13})]), 0
    yield case([horror(), DORIC], [j(0)], [p(0, levels={16: 34, 6: 99})]), None
    for stage in [1, 2, 3]:
        for key, west, east, door in [(0, 0, 0, 0), (1, 0, 0, 0), (0, 1, 1, 0), (1, 1, 0, 0), (1, 0, 1, 0), (1, 1, 1, 0),
                                      (1, 1, 1, 1), (0, 0, 0, 1), (2, 1, 1, 1)]:
            yield case([horror(), DORIC], [j(stage)], [p(stage, {38: key, 36: west, 37: east, 39: door})]), \
                0 if (key, west, east, door) == (1, 1, 1, 1) else None
    for tar, lit, lens in [(1, 0, 0), (0, 1, 0), (0, 0, 1), (1, 1, 1), (1, 1, 0)]:
        yield case([horror(), DORIC], [j(3)], [p(3, {38: 1, 36: 1, 37: 1, 39: 1, 46: tar, 48: lit, 47: lens})]), None
    for stage in [4, 5]:
        for door in [0, 1]:
            yield case([horror(), DORIC], [j(stage)], [p(stage, {35: door})]), 0 if door else None
    for access in [None, True, False]:
        attributes = None if access is None else {'/save:god_books:access': access}
        yield case([horror(), DORIC], [j(100)], [p(100, attributes=attributes)]), 0 if access else None
    for stage in [6, 9, 10, 99, 101]:
        yield case([horror(), DORIC], [j(stage)], [p(stage)]), None
    yield case([horror(), DORIC], [j(100)], [p(5, {38: 1})]), None
    finish = [op('finish', quest=HQ), op('close_reward'), j(100)]
    yield case([horror(), DORIC], finish, [p(5, points=12, attributes={'/save:hftd:babyDag': True})]), 0
    yield case([horror(), DORIC], [op('finish', quest=HQ), op('finish', quest=HQ)], [p(5)]), None
    every = {'/save:needs-casket': True, '/save:god_books:access': True, '/save:hftd:babyDag': True}
    yield case([horror(), DORIC], [op('reset', quest=HQ)], [p(100, attributes=every)]), 0
    yield case([horror(), DORIC], [op('reset', quest=HQ)], [p(0)]), None
    for stage in [0, 1, 2, 3, 4, 5, 9, 10, 11, 100]:
        yield case([horror(), DORIC], [op('sync_tab')], [p(stage)]), 0 if stage in (5, 100) else None
    for stage in [1, 2, 5, 100]:
        yield case([horror(), DORIC], [op('api_set_stage', quest=HQ, stage=stage)], [p(stage - 1 if stage < 100 else 5)]), \
            0 if stage == 2 else None
    yield case([horror(), DORIC], [op('start', quest=HQ), j(1), op('get_config', quest=HQ, stage=0),
                                   op('get_config', quest=HQ, stage=3), op('get_config', quest=HQ, stage=100),
                                   op('to_string', quest=HQ)]), 0
    yield case([horror(when='scan'), DORIC], [op('get_quest', quest=HQ), j(2)]), None
    yield case([horror(), DORIC], [op('has_requirements', quest=HQ), op('is_started', quest=HQ)], [p(4)]), None



def sheep_cases():
    # SheepShearer (the unchanged class): the journal draws from the stage argument (0; 10 and 90 the wool still to
    # collect: 20 less the saved count less the balls held, capped at what is still required; 100), and the finish
    # (the shears' model, the reward lines, the Crafting experience, the 60 coins added or dropped, the two saved
    # attributes removed).
    S = 28
    SS = 'SHEEP_SHEARER'
    D = '/save:sheep-shearer:num-balls-of-wool-delivered'
    P = '/save:sheep-shearer:is-penguin-sheep-sheared'
    j = lambda stage: op('draw_journal', quest=SS, stage=stage)
    for stage, sweep in [(0, 0), (100, 0), (5, None), (99, None), (101, None)]:
        yield case([sheep(), DORIC], [j(stage)], [player(stages=[(S, stage)])]), sweep
    for stage, delivered, balls, sweep in [(10, None, None, 0), (10, 0, 20, 0), (10, 5, 3, 0), (10, 5, 15, None), (10, 5, 40, None),
                                           (10, 19, 1, None), (10, 20, 0, None), (90, 20, 0, 0), (90, 12, 2, None), (10, 25, 0, None),
                                           (10, -3, 30, None)]:
        attributes = {D: delivered} if delivered is not None else None
        inventory = {1759: balls} if balls else None
        yield case([sheep(), DORIC], [j(stage)], [player(stages=[(S, stage)], attributes=attributes, inventory=inventory)]), sweep
    yield case([sheep(), DORIC], [j(100)], [player(stages=[(S, 10)], attributes={D: 3})]), None
    for room, sweep in [(None, 0), (False, 0)]:
        p = player(stages=[(S, 90)], points=2, room=room, attributes={D: 20, P: True})
        yield case([sheep(), DORIC], [op('finish', quest=SS), op('close_reward'), j(100)], [p]), sweep
    yield case([sheep(), DORIC], [op('finish', quest=SS), op('finish', quest=SS)], [player(stages=[(S, 90)])]), None
    yield case([sheep(), DORIC], [op('start', quest=SS), j(10), op('set_stage', quest=SS, stage=90), op('get_config', quest=SS, stage=10),
                                  op('get_config', quest=SS, stage=90), op('get_config', quest=SS, stage=100), op('to_string', quest=SS)]), 0
    yield case([sheep(when='scan'), DORIC], [op('get_quest', quest=SS), j(10)]), None
    yield case([sheep(), DORIC], [op('has_requirements', quest=SS), op('is_started', quest=SS)], [player(stages=[(S, 10)])]), None

def witch_cases():
    # WitchsPotion (the unchanged class): the journal draws from the stage argument (0; 1 to 39 each ingredient held
    # or needed, from inInventory; 40 to 99; 100; any other nothing more), and the finish (ContentAPI
    # sendItemZoomOnInterface's eye of newt at its default zoom, the reward lines, the Magic experience).
    W = 31
    WP = 'WITCHS_POTION'
    j = lambda stage: op('draw_journal', quest=WP, stage=stage)
    for stage, sweep in [(0, 0), (40, 0), (99, None), (100, 0), (101, None), (-1, None)]:
        yield case([witch(), DORIC], [j(stage)], [player(stages=[(W, stage)])]), sweep
    for stage, held, sweep in [(20, (), 0), (20, (1957, 300, 2146, 221), 0), (1, (1957,), None), (39, (300, 221), None),
                               (20, (2146,), None), (10, (221, 1957, 2146), None)]:
        inventory = {i: 1 for i in held} or None
        yield case([witch(), DORIC], [j(stage)], [player(stages=[(W, stage)], inventory=inventory)]), sweep
    yield case([witch(), DORIC], [j(100)], [player(stages=[(W, 20)], inventory={1957: 1})]), None
    for room, sweep in [(None, 0), (False, None)]:
        p = player(stages=[(W, 40)], points=3, room=room)
        yield case([witch(), DORIC], [op('finish', quest=WP), op('close_reward'), j(100)], [p]), sweep
    yield case([witch(), DORIC], [op('finish', quest=WP), op('finish', quest=WP)], [player(stages=[(W, 40)])]), None
    yield case([witch(), DORIC], [op('start', quest=WP), j(10), op('set_stage', quest=WP, stage=20), op('set_stage', quest=WP, stage=40),
                                  op('get_config', quest=WP, stage=10), op('get_config', quest=WP, stage=40),
                                  op('get_config', quest=WP, stage=100), op('to_string', quest=WP)]), 0
    yield case([witch(when='scan'), DORIC], [op('get_quest', quest=WP), j(20)]), None
    yield case([witch(), DORIC], [op('has_requirements', quest=WP), op('is_started', quest=WP)], [player(stages=[(W, 20)])]), None

def doric_cases():
    # DoricsQuest (the unchanged class): the journal draws from the stage argument (0; 1 to 99 each material crossed
    # when held, from inInventory with its amount; 100; any other nothing more), and the finish (ContentAPI
    # sendItemZoomOnInterface's steel pickaxe, the four reward lines, the Mining experience, the 180 coins added or
    # dropped, doric-angy-count removed). SHEEP is the second registered quest (DORIC's place in the other groups).
    D = 17
    DQ = 'DORICS_QUEST'
    j = lambda stage: op('draw_journal', quest=DQ, stage=stage)
    for stage, sweep in [(0, 0), (100, 0), (101, None), (-1, None)]:
        yield case([doric(), SHEEP], [j(stage)], [player(stages=[(D, stage)])]), sweep
    for stage, held, sweep in [(10, {}, 0), (10, {434: 6, 436: 4, 440: 2}, 0), (1, {434: 5, 436: 4, 440: 1}, None),
                               (99, {434: 7, 440: 3}, None), (50, {436: 4}, None), (10, {434: 6}, None)]:
        yield case([doric(), SHEEP], [j(stage)], [player(stages=[(D, stage)], inventory=held or None)]), sweep
    yield case([doric(), SHEEP], [j(100)], [player(stages=[(D, 10)], inventory={434: 6})]), None
    for room, sweep in [(None, 0), (False, None)]:
        p = player(stages=[(D, 10)], points=4, room=room, attributes={'doric-angy-count': 3, 'pre-dq:doric-angy-count': 2})
        yield case([doric(), SHEEP], [op('finish', quest=DQ), op('close_reward'), j(100)], [p]), sweep
    yield case([doric(), SHEEP], [op('finish', quest=DQ), op('finish', quest=DQ)], [player(stages=[(D, 10)])]), None
    yield case([doric(), SHEEP], [op('start', quest=DQ), j(10), op('set_stage', quest=DQ, stage=50),
                                  op('get_config', quest=DQ, stage=10), op('get_config', quest=DQ, stage=100),
                                  op('to_string', quest=DQ)]), 0
    yield case([doric(when='scan'), SHEEP], [op('get_quest', quest=DQ), j(10)]), None
    yield case([doric(), SHEEP], [op('has_requirements', quest=DQ), op('is_started', quest=DQ)], [player(stages=[(D, 10)])]), None

def vampire_cases():
    # VampireSlayer (the unchanged class): the journal draws its lines from getStage(player), not the argument (0, 10,
    # 20, 30 and 100 exactly; any other nothing more), and the finish (the Attack experience through
    # getSkills().addExperience, the two reward lines and the stake's model through PacketDispatch). DORIC is the
    # second registered quest.
    V = 30
    VS = 'VAMPIRE_SLAYER'
    j = lambda stage: op('draw_journal', quest=VS, stage=stage)
    for stage, sweep in [(0, 0), (10, 0), (20, 0), (30, 0), (100, 0), (1, None), (29, None), (99, None), (101, None), (-1, None)]:
        yield case([vampire(), DORIC], [j(stage)], [player(stages=[(V, stage)])]), sweep
    # The argument and the saved stage disagree: the lines follow the save.
    yield case([vampire(), DORIC], [j(100)], [player(stages=[(V, 10)])]), None
    yield case([vampire(), DORIC], [j(0)], [player(stages=[(V, 30)])]), None
    yield case([vampire(), DORIC], [j(30)], [player()]), None
    for room, sweep in [(None, 0), (False, None)]:
        p = player(stages=[(V, 30)], points=4, room=room)
        yield case([vampire(), DORIC], [op('finish', quest=VS), op('close_reward'), j(100)], [p]), sweep
    yield case([vampire(), DORIC], [op('finish', quest=VS), op('finish', quest=VS)], [player(stages=[(V, 30)])]), None
    yield case([vampire(), DORIC], [op('start', quest=VS), j(10), op('set_stage', quest=VS, stage=20), j(20),
                                    op('set_stage', quest=VS, stage=30), op('get_config', quest=VS, stage=10),
                                    op('get_config', quest=VS, stage=100), op('to_string', quest=VS)]), 0
    yield case([vampire(when='scan'), DORIC], [op('get_quest', quest=VS), j(10)]), None
    yield case([vampire(), DORIC], [op('has_requirements', quest=VS), op('is_started', quest=VS)], [player(stages=[(V, 20)])]), None

def pirate_cases():
    # PiratesTreasure (the unchanged class): newInstance defines PiratesTreasurePlugin (a compile-only stand-in,
    # recorded by definePlugin); the journal by the argument stage: 10 with and without the rum, 20 by pirate-read
    # (with the note held, banked or lost), the note held, the key held or lost; 0 and 100; any other stage only the
    # base body. The finish: the reward lines, the casket's model, both attributes removed, the casket added or
    # dropped without room. VAMPIRE is the second registered quest.
    P = 23
    PT = 'PIRATES_TREASURE'
    RUM, KEY, NOTE = 431, 432, 433
    j = lambda stage: op('draw_journal', quest=PT, stage=stage)
    for stage, sweep in [(0, 0), (10, 0), (20, 0), (100, 0), (1, None), (30, None), (-1, None)]:
        yield case([pirate(), VAMPIRE], [j(stage)], [player(stages=[(P, stage)])]), sweep
    yield case([pirate(), VAMPIRE], [j(10)], [player(stages=[(P, 10)], inventory={RUM: 1})]), 0
    read = {'pirate-read': True}
    for name, kw, sweep in [('lost', {}, 0), ('held', {'inventory': {NOTE: 1}}, 0), ('banked', {'bank': {NOTE: 1}}, None)]:
        yield case([pirate(), VAMPIRE], [j(20)], [player(stages=[(P, 20)], attributes=read, **kw)]), sweep
    yield case([pirate(), VAMPIRE], [j(20)], [player(stages=[(P, 20)], inventory={NOTE: 1})]), 0
    yield case([pirate(), VAMPIRE], [j(20)], [player(stages=[(P, 20)], inventory={KEY: 1})]), 0
    yield case([pirate(), VAMPIRE], [j(20)], [player(stages=[(P, 20)], inventory={KEY: 1, NOTE: 1})]), None
    yield case([pirate(), VAMPIRE], [j(20)], [player(stages=[(P, 10)])]), None
    attrs = {'pirate-read': True, 'gardener-attack': True}
    for room, sweep in [(None, 0), (False, 0)]:
        p = player(stages=[(P, 20)], points=4, room=room, attributes=attrs)
        yield case([pirate(), VAMPIRE], [op('finish', quest=PT), op('close_reward'), j(100)], [p]), sweep
    yield case([pirate(), VAMPIRE], [op('finish', quest=PT), op('finish', quest=PT)], [player(stages=[(P, 20)])]), None
    yield case([pirate(), VAMPIRE], [op('start', quest=PT), j(10), op('set_stage', quest=PT, stage=20), j(20),
                                     op('get_config', quest=PT, stage=10), op('get_config', quest=PT, stage=100),
                                     op('to_string', quest=PT)]), 0
    yield case([pirate(when='scan'), VAMPIRE], [op('get_quest', quest=PT), j(10)]), 0
    yield case([pirate(), VAMPIRE], [op('has_requirements', quest=PT), op('is_started', quest=PT)], [player(stages=[(P, 20)])]), None
def digsite_cases():
    # TheDigSite (the unchanged class): the journal before it starts (the three levels met, unmet and at the edge),
    # at every stage (its blocks read the repository's stage, not the argument), the students' errands at stages 3, 4
    # and 5 attribute by attribute (each read short-circuits as the source's || and &&), all of them, the finish (model
    # 17343 and its angle, the reward lines, the Mining and Herblore experience, the two gold bars) and its reward
    # screen's close, reset (the sixteen saved attributes) and the config.
    D = 47
    DS = 'THE_DIG_SITE'
    j = lambda stage: op('draw_journal', quest=DS, stage=stage)
    A = lambda name: '/save:quest:thedigsite-' + name
    for levels, sweep in [(None, 0), ({16: 10, 15: 10, 17: 25}, 0), ({16: 9, 15: 99, 17: 24}, None), ({16: 99, 15: 9, 17: 25}, None)]:
        yield case([digsite(), DORIC], [j(0)], [player(stages=[(D, 0)], levels=levels)]), sweep
    for stage in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 99, 100, 101]:
        yield case([digsite(), DORIC], [j(stage)], [player(stages=[(D, stage)])]), 0 if stage in (3, 11, 100) else None
    yield case([digsite(), DORIC], [j(100)], [player(stages=[(D, 4)])]), None
    one = ['studentgreenexam1talked', 'studentgreenexam1obtainanswer', 'studentpurpleexam1talked',
           'studentpurplexam1obtainanswer', 'studentbrownexam1talked', 'studentbrownexam1obtainanswer']
    two = ['studentgreenexam2obtainanswer', 'studentpurplexam2obtainanswer', 'studentbrownexam2obtainanswer']
    three = ['studentgreenexam3obtainanswer', 'studentpurpleexam3talked', 'studentpurplexam3obtainanswer',
             'studentbrownexam3obtainanswer']
    for stage, names in [(3, one), (4, two), (5, three)]:
        for name in names:
            yield case([digsite(), DORIC], [j(stage)], [player(stages=[(D, stage)], attributes={A(name): True})]), None
        every = {A(n): True for n in names}
        yield case([digsite(), DORIC], [j(stage)], [player(stages=[(D, stage)], attributes=every)]), 0
        yield case([digsite(), DORIC], [j(stage)], [player(stages=[(D, stage)], attributes=dict(every, **{A(names[-1]): False}))]), None
    yield case([digsite(), DORIC], [j(3)], [player(stages=[(D, 3)], attributes={A(one[1]): True, A(one[3]): True})]), None
    yield case([digsite(), DORIC], [j(2)], [player(stages=[(D, 2)], attributes={A(n): True for n in one + two + three})]), None
    yield case([digsite(), DORIC], [j(3)], [player(stages=[(D, 3)], attributes={A(one[0]): 'yes'})]), None
    finish = [op('finish', quest=DS), op('close_reward'), j(100)]
    yield case([digsite(), DORIC], finish, [player(stages=[(D, 11)], points=20)]), 0
    yield case([digsite(), DORIC], [op('finish', quest=DS), op('finish', quest=DS)], [player(stages=[(D, 11)])]), None
    every = {A(n): True for n in one + two + three + ['panningguidetea', 'ropenortheastwinch', 'ropewestwinch']}
    yield case([digsite(), DORIC], [op('reset', quest=DS)], [player(stages=[(D, 9)], attributes=every)]), 0
    yield case([digsite(), DORIC], [op('start', quest=DS), j(10), op('set_stage', quest=DS, stage=3),
                                    op('get_config', quest=DS, stage=0), op('get_config', quest=DS, stage=5),
                                    op('get_config', quest=DS, stage=100), op('sync_tab'), op('to_string', quest=DS)]), 0
    yield case([digsite('scan'), DORIC], [op('get_quest', quest=DS)]), None
    yield case([digsite(), DORIC], [op('has_requirements', quest=DS), op('is_started', quest=DS)],
               [player(stages=[(D, 4)])]), None


def waterfall_cases():
    # WaterfallQuest (the unchanged class): the journal reads the repository's stage (not the argument), the start
    # (ContentAPI getQuestStage), the pebble held, the amulet held or worn and the two chambers (one getLocation per
    # coordinate read, short-circuited), then draws: not started; 10, 20, 30 with each mix of pebble, amulet and
    # chamber; 100. The finish (title, diamond model, six reward lines, Strength and Attack experience, the three
    # stacks added or dropped) and its close; setStage's updateVarps (varp 65 at the stage over ten) through set_stage,
    # setQuestStage and the tab's synchronisation; the config.
    W = 65
    WQ = 'WATERFALL_QUEST'
    j = lambda stage: op('draw_journal', quest=WQ, stage=stage)

    def p(stage, **kw):
        return player(stages=[(W, stage)], **kw)
    yield case([waterfall(), DORIC], [j(0)], [p(0)]), 0
    yield case([waterfall(), DORIC], [j(10)], [p(0)]), None
    for stage in [10, 20, 30, 100]:
        yield case([waterfall(), DORIC], [j(stage)], [p(stage)]), 0
    for stage in [5, 15, 25, 31, 99, 101, -1]:
        yield case([waterfall(), DORIC], [j(0)], [p(stage)]), None
    tomb, chamber = (2565, 9910, 0), (2604, 9905, 0)
    for inv, eq, loc in [({294: 1}, None, None), ({295: 1}, None, None), (None, {295: 1}, None), (None, None, tomb),
                         (None, None, chamber), ({294: 1, 295: 1}, None, chamber), (None, None, (2561, 9917, 0)),
                         (None, None, (2570, 9901, 0)), (None, None, (2560, 9910, 0)), (None, None, (2599, 9916, 0)),
                         (None, None, (2608, 9917, 0)), (None, None, (2609, 9905, 0)), ({294: 2}, None, None)]:
        for stage in [20, 30]:
            yield case([waterfall(), DORIC], [j(stage)], [p(stage, inventory=inv, equipment=eq, location=loc)]), \
                0 if stage == 30 and loc == chamber and inv else None
    yield case([waterfall(), DORIC], [j(100)], [p(100, inventory={294: 1, 295: 1}, location=chamber)]), None
    finish = [op('finish', quest=WQ), op('close_reward'), j(100)]
    for room, sweep in [(None, 0), (False, None)]:
        yield case([waterfall(), DORIC], finish, [p(30, points=4, room=room)]), sweep
    yield case([waterfall(), DORIC], [op('finish', quest=WQ), op('finish', quest=WQ)], [p(30)]), None
    for stage in [0, 10, 20, 25, 30, 99, 100]:
        yield case([waterfall(), DORIC], [op('sync_tab')], [p(stage)]), 0 if stage in (20, 100) else None
    for stage in [10, 20, 30, 35, 100]:
        yield case([waterfall(), DORIC], [op('set_stage', quest=WQ, stage=stage), op('api_stage', quest=WQ)],
                   [p(10 if stage > 10 else 0)]), 0 if stage == 20 else None
        yield case([waterfall(), DORIC], [op('api_set_stage', quest=WQ, stage=stage)], [p(0)]), None
    yield case([waterfall(), DORIC], [op('set_stage', quest=WQ, stage=10)], [p(30)]), None
    yield case([waterfall(), DORIC], [op('start', quest=WQ), j(10), op('get_config', quest=WQ, stage=0),
                                      op('get_config', quest=WQ, stage=10), op('get_config', quest=WQ, stage=100),
                                      op('to_string', quest=WQ)]), 0
    yield case([waterfall(), DORIC], [op('api_start', quest=WQ), op('api_finish', quest=WQ)], [p(0)]), None
    yield case([waterfall(when='scan'), DORIC], [op('get_quest', quest=WQ), j(20)], [p(20)]), None
    yield case([waterfall(), DORIC], [op('has_requirements', quest=WQ), op('is_started', quest=WQ), op('reset', quest=WQ)],
               [p(20)]), None


def monks_cases():
    # MonksFriend (the unchanged class): the journal draws the argument's stage (0; 10; 20 to 49 the blanket struck;
    # 30 Cedric's search; 50 to 99 and 100 the cart, the party and QUEST COMPLETE); the finish (the law rune's model,
    # three reward lines, Woodcutting experience, eight law runes added, a full inventory adding nothing) and its
    # close; setStage through set_stage, setQuestStage and the tab's synchronisation; the config.
    M = 89
    MQ = 'MONKS_FRIEND'
    j = lambda stage: op('draw_journal', quest=MQ, stage=stage)

    def p(stage, **kw):
        return player(stages=[(M, stage)], **kw)
    for stage in [0, 10, 20, 30, 40, 41, 42, 50, 99, 100]:
        yield case([monks(), DORIC], [j(stage)], [p(stage)]), 0 if stage in (0, 30, 100) else None
    for stage in [5, 101, -1]:
        yield case([monks(), DORIC], [j(stage)], [p(stage)]), None
    finish = [op('finish', quest=MQ), op('close_reward'), j(100)]
    yield case([monks(), DORIC], finish, [p(50, points=4)]), 0
    yield case([monks(), DORIC], finish, [p(50, inventory={i: 1 for i in range(1000, 1028)})]), None
    yield case([monks(), DORIC], [op('finish', quest=MQ), op('finish', quest=MQ)], [p(50)]), None
    for stage in [0, 10, 50, 100]:
        yield case([monks(), DORIC], [op('sync_tab')], [p(stage)]), 0 if stage == 50 else None
    for stage in [10, 20, 50, 100]:
        yield case([monks(), DORIC], [op('set_stage', quest=MQ, stage=stage), op('api_stage', quest=MQ)],
                   [p(10 if stage > 10 else 0)]), 0 if stage == 20 else None
    yield case([monks(), DORIC], [op('start', quest=MQ), j(10), op('get_config', quest=MQ, stage=0),
                                  op('get_config', quest=MQ, stage=10), op('get_config', quest=MQ, stage=100),
                                  op('to_string', quest=MQ)]), 0
    yield case([monks(), DORIC], [op('api_start', quest=MQ), op('api_finish', quest=MQ)], [p(0)]), None
    yield case([monks(when='scan'), DORIC], [op('get_quest', quest=MQ), j(20)], [p(20)]), None


def clock_cases():
    # ClockTower (the unchanged class): the journal draws the player's own stage (getStage shadows the argument: 0;
    # 1 to 10 with each cog's attribute, placed or not; 100 QUEST COMPLETE; others nothing); the finish (the title,
    # the coins' model, two reward lines, 500 coins added or dropped) and its close; setStage, the tab, the config.
    C = 38
    CQ = 'CLOCK_TOWER'
    j = lambda stage: op('draw_journal', quest=CQ, stage=stage)
    cog = lambda c: '/save:quest:clocktower-%scogplaced' % c

    def p(stage, **kw):
        return player(stages=[(C, stage)], **kw)
    for stage in [0, 1, 2, 4, 5, 10, 11, 99, 100, -1]:
        yield case([clock(), DORIC], [j(stage)], [p(stage)]), 0 if stage in (0, 1, 100) else None
    yield case([clock(), DORIC], [j(0)], [p(3)]), None
    for placed in [['blue'], ['black', 'red'], ['white'], ['blue', 'black', 'white', 'red']]:
        yield case([clock(), DORIC], [j(len(placed) + 1)],
                   [p(len(placed) + 1, attributes={cog(c): True for c in placed})]), 0 if len(placed) == 2 else None
    yield case([clock(), DORIC], [j(2)], [p(2, attributes={cog('blue'): False})]), None
    finish = [op('finish', quest=CQ), op('close_reward'), j(100)]
    yield case([clock(), DORIC], finish, [p(5, points=4)]), 0
    yield case([clock(), DORIC], finish, [p(5, inventory={i: 1 for i in range(1000, 1028)})]), None
    yield case([clock(), DORIC], finish, [p(5, inventory={995: 100})]), None
    yield case([clock(), DORIC], [op('finish', quest=CQ), op('finish', quest=CQ)], [p(5)]), None
    for stage in [0, 1, 5, 100]:
        yield case([clock(), DORIC], [op('sync_tab')], [p(stage)]), 0 if stage == 5 else None
    for stage in [1, 2, 5, 100]:
        yield case([clock(), DORIC], [op('set_stage', quest=CQ, stage=stage), op('api_stage', quest=CQ)],
                   [p(1 if stage > 1 else 0)]), 0 if stage == 2 else None
    yield case([clock(), DORIC], [op('start', quest=CQ), j(1), op('get_config', quest=CQ, stage=0),
                                  op('get_config', quest=CQ, stage=1), op('get_config', quest=CQ, stage=100),
                                  op('to_string', quest=CQ)]), 0
    yield case([clock(), DORIC], [op('api_start', quest=CQ), op('api_finish', quest=CQ)], [p(0)]), None
    yield case([clock(when='scan'), DORIC], [op('get_quest', quest=CQ), j(2)], [p(2)]), None


def tree_cases():
    # TreeGnomeVillage (the unchanged class): the journal by the argument's stage (0; 10; 20; 25; 30 with each
    # tracker's attribute; 31; 40; 99; 100) and the orbs held; the finish (the amulet's model, three reward lines,
    # Attack experience, the amulet added or dropped, the tab) and its close; setStage, the tab, the config.
    T = 125
    TQ = 'TREE_GNOME_VILLAGE'
    j = lambda stage: op('draw_journal', quest=TQ, stage=stage)

    def p(stage, **kw):
        return player(stages=[(T, stage)], **kw)
    for stage in [0, 10, 11, 20, 25, 30, 31, 32, 40, 41, 99, 100, -1]:
        yield case([tree(), DORIC], [j(stage)], [p(stage)]), 0 if stage in (0, 25, 30, 100) else None
    for found in [[1], [2, 3], [1, 2, 3]]:
        yield case([tree(), DORIC], [j(30)],
                   [p(30, attributes={'treegnome:tracker%d' % n: True for n in found})]), 0 if len(found) == 2 else None
    yield case([tree(), DORIC], [j(31)], [p(31, inventory={587: 1})]), 0
    yield case([tree(), DORIC], [j(40)], [p(40, inventory={588: 1})]), 0
    yield case([tree(), DORIC], [j(10)], [p(10, inventory={587: 1, 588: 1})]), None
    finish = [op('finish', quest=TQ), op('close_reward'), j(100)]
    yield case([tree(), DORIC], finish, [p(99, points=4)]), 0
    yield case([tree(), DORIC], finish, [p(99, inventory={i: 1 for i in range(1000, 1028)})]), None
    yield case([tree(), DORIC], [op('finish', quest=TQ), op('finish', quest=TQ)], [p(99)]), None
    for stage in [0, 10, 99, 100]:
        yield case([tree(), DORIC], [op('sync_tab')], [p(stage)]), 0 if stage == 99 else None
    for stage in [10, 30, 99, 100]:
        yield case([tree(), DORIC], [op('set_stage', quest=TQ, stage=stage), op('api_stage', quest=TQ)],
                   [p(10 if stage > 10 else 0)]), 0 if stage == 30 else None
    yield case([tree(), DORIC], [op('start', quest=TQ), j(10), op('get_config', quest=TQ, stage=0),
                                 op('get_config', quest=TQ, stage=10), op('get_config', quest=TQ, stage=100),
                                 op('to_string', quest=TQ)]), 0
    yield case([tree(), DORIC], [op('api_start', quest=TQ), op('api_finish', quest=TQ)], [p(0)]), None
    yield case([tree(when='scan'), DORIC], [op('get_quest', quest=TQ), j(30)], [p(30)]), None


def ghost_cases():
    # RestlessGhost (the unchanged class): newInstance defines OldCronDialogue (a compile-only stand-in, recorded by
    # definePlugin); the journal at each stage it draws (0, 10, 20, 30, 40, 100) and any other only the base body;
    # the finish: the reward lines, the skull's model, the Prayer experience, the chatbox closed, varp 728 and the
    # game attribute restless-ghost:urhney removed. PIRATE's base quest is the second registered quest.
    G = 25
    RG = 'THE_RESTLESS_GHOST'
    PT = quest('PIRATES_TREASURE', 23, 22, 2, [71, 0, 1, 4])
    j = lambda stage: op('draw_journal', quest=RG, stage=stage)
    for stage, sweep in [(0, 0), (10, 0), (20, 0), (30, 0), (40, 0), (100, 0), (5, None), (-1, None)]:
        yield case([ghost(), PT], [j(stage)], [player(stages=[(G, stage)])]), sweep
    yield case([ghost(), PT], [j(30)], [player(stages=[(G, 40)])]), None
    p = player(stages=[(G, 40)], points=3, attributes={'restless-ghost:urhney': True})
    yield case([ghost(), PT], [op('finish', quest=RG), op('close_reward'), j(100)], [p]), 0
    yield case([ghost(), PT], [op('finish', quest=RG), op('finish', quest=RG)], [player(stages=[(G, 40)])]), None
    yield case([ghost(), PT], [op('start', quest=RG), j(10), op('set_stage', quest=RG, stage=20), j(20),
                               op('get_config', quest=RG, stage=10), op('get_config', quest=RG, stage=100),
                               op('to_string', quest=RG)]), 0
    yield case([ghost(when='scan'), PT], [op('get_quest', quest=RG), j(10)]), 0
    yield case([ghost(), PT], [op('has_requirements', quest=RG), op('is_started', quest=RG)], [player(stages=[(G, 20)])]), None

def ernest_cases():
    # ErnestTheChicken (the unchanged class): newInstance defines its nested ErnestNPC and ErnestChickenNPC (recorded
    # by definePlugins); the journal at each stage it draws (0, 10, 20 with each machine part held or not, 100) and any
    # other only the base body; the finish (unlocked, the message, the reward lines, both game attributes removed, the
    # chicken's model, the coins added or dropped where the player stands, the Killerwatt varbit); updateVarps (the
    # varbit by completion) alone and through setStage and the tab's sync.
    E = 19
    ET = 'ERNEST_THE_CHICKEN'
    PT = quest('PIRATES_TREASURE', 23, 22, 2, [71, 0, 1, 4])
    j = lambda stage: op('draw_journal', quest=ET, stage=stage)
    for stage, sweep in [(0, 0), (10, 0), (20, 0), (100, 0), (5, None), (-1, None), (30, None)]:
        yield case([ernest(), PT], [j(stage)], [player(stages=[(E, stage)])]), sweep
    for held in [{277: 1}, {271: 1}, {276: 1}, {277: 1, 271: 1, 276: 1}]:
        yield case([ernest(), PT], [j(20)], [player(stages=[(E, 20)], inventory=held)]), None
    yield case([ernest(), PT], [j(20)], [player(stages=[(E, 10)])]), None
    yield case([ernest(), PT], [j(10)], [player(stages=[(E, 0)])]), None
    p = player(stages=[(E, 20)], points=3, attributes={'piranhas-killed': True, 'pressure-gauge': True})
    yield case([ernest(), PT], [op('finish', quest=ET), op('close_reward'), j(100)], [p]), 0
    yield case([ernest(), PT], [op('finish', quest=ET)], [player(stages=[(E, 20)], room=False, location=(3109, 3366, 0))]), 0
    yield case([ernest(), PT], [op('finish', quest=ET), op('finish', quest=ET)], [player(stages=[(E, 20)])]), None
    yield case([ernest(), PT], [op('start', quest=ET), j(10), op('set_stage', quest=ET, stage=20), j(20),
                                op('set_stage', quest=ET, stage=100), op('get_config', quest=ET, stage=10),
                                op('get_config', quest=ET, stage=100), op('to_string', quest=ET)]), 0
    for stage in [0, 20, 100]:
        yield case([ernest(), PT], [op('sync_tab')], [player(stages=[(E, stage)])]), 0 if stage == 100 else None
    yield case([ernest(when='scan'), PT], [op('get_quest', quest=ET), j(10)]), 0
    yield case([ernest(), PT], [op('has_requirements', quest=ET), op('is_started', quest=ET)], [player(stages=[(E, 20)])]), None


def bkf_cases():
    # BlackKnightsFortress (the unchanged class): newInstance defines BKCabbagePlugin, BKFortressPlugin and
    # SirAmikVarzeDialogue (compile-only stand-ins, recorded by definePlugins); the journal by the argument stage (0
    # with fewer or at least 12 quest points, 10, 20, 30, 100; any other only the base body); the finish (the two
    # reward lines and the model).
    B = 14
    BK = 'BLACK_KNIGHTS_FORTRESS'
    PT = quest('PIRATES_TREASURE', 23, 22, 2, [71, 0, 1, 4])
    j = lambda stage: op('draw_journal', quest=BK, stage=stage)
    for stage, sweep in [(0, 0), (10, 0), (20, 0), (30, 0), (100, 0), (5, None), (-1, None)]:
        yield case([bkf(), PT], [j(stage)], [player(stages=[(B, stage)])]), sweep
    for points, sweep in [(11, None), (12, 0), (40, None)]:
        yield case([bkf(), PT], [j(0)], [player(points=points)]), sweep
    yield case([bkf(), PT], [j(30)], [player(stages=[(B, 10)])]), None
    yield case([bkf(), PT], [op('finish', quest=BK), op('close_reward'), j(100)], [player(stages=[(B, 30)], points=12)]), 0
    yield case([bkf(), PT], [op('finish', quest=BK), op('finish', quest=BK)], [player(stages=[(B, 30)])]), None
    yield case([bkf(), PT], [op('start', quest=BK), j(10), op('set_stage', quest=BK, stage=20), j(20),
                             op('get_config', quest=BK, stage=10), op('get_config', quest=BK, stage=100),
                             op('to_string', quest=BK)]), 0
    yield case([bkf(when='scan'), PT], [op('get_quest', quest=BK), j(10)]), 0
    yield case([bkf(), PT], [op('has_requirements', quest=BK), op('is_started', quest=BK)], [player(stages=[(B, 20)])]), None

def sword_cases():
    # TheKnightsSword (the unchanged class): the journal by the argument stage (0, 10, 20, 30, 40, 50 with and without
    # the portrait, 60 with the sword held, worn, banked or lost, 100; any other only the base body); the finish (the
    # reward lines, the sword's model, the Smithing experience).
    K = 22
    KS = 'THE_KNIGHTS_SWORD'
    PT = quest('PIRATES_TREASURE', 23, 22, 2, [71, 0, 1, 4])
    j = lambda stage: op('draw_journal', quest=KS, stage=stage)
    for stage, sweep in [(0, 0), (10, 0), (20, 0), (30, 0), (40, 0), (50, 0), (60, 0), (100, 0), (5, None), (70, None)]:
        yield case([sword(), PT], [j(stage)], [player(stages=[(K, stage)])]), sweep
    yield case([sword(), PT], [j(50)], [player(stages=[(K, 50)], inventory={666: 1})]), 0
    for kw, sweep in [({'inventory': {667: 1}}, 0), ({'equipment': {667: 1}}, None), ({'bank': {667: 1}}, None)]:
        yield case([sword(), PT], [j(60)], [player(stages=[(K, 60)], **kw)]), sweep
    yield case([sword(), PT], [op('finish', quest=KS), op('close_reward'), j(100)], [player(stages=[(K, 60)], points=3)]), 0
    yield case([sword(), PT], [op('finish', quest=KS), op('finish', quest=KS)], [player(stages=[(K, 60)])]), None
    yield case([sword(), PT], [op('start', quest=KS), j(10), op('set_stage', quest=KS, stage=20), j(20),
                               op('get_config', quest=KS, stage=10), op('get_config', quest=KS, stage=100),
                               op('to_string', quest=KS)]), 0
    yield case([sword(when='scan'), PT], [op('get_quest', quest=KS), j(10)]), None
    yield case([sword(), PT], [op('has_requirements', quest=KS), op('is_started', quest=KS)], [player(stages=[(K, 20)])]), None

def goblin_cases():
    # GoblinDiplomacy (the unchanged class): newInstance defines GDiplomacyCutscene, GoblinDiplomacyPlugin and
    # GrubfootDialogue (compile-only stand-ins, recorded by definePlugins); the journal by the argument stage (0; 10,
    # 20 and 30 with and without their armour held; 100; any other only the base body); getConfig by stage (varp 62);
    # the finish (the reward lines, the model, the Crafting experience, the gold bar added or dropped).
    G = 19
    GD = 'GOBLIN_DIPLOMACY'
    PT = quest('PIRATES_TREASURE', 23, 22, 2, [71, 0, 1, 4])
    j = lambda stage: op('draw_journal', quest=GD, stage=stage)
    for stage, sweep in [(0, 0), (10, 0), (20, 0), (30, 0), (100, 0), (5, None), (-1, None), (40, None)]:
        yield case([goblin(), PT], [j(stage)], [player(stages=[(G, stage)])]), sweep
    for stage, item in [(10, 286), (20, 287), (30, 288), (10, 287), (30, 286)]:
        yield case([goblin(), PT], [j(stage)], [player(stages=[(G, stage)], inventory={item: 1})]), 0
    yield case([goblin(), PT], [j(30)], [player(stages=[(G, 10)])]), None
    yield case([goblin(), PT], [op('get_config', quest=GD, stage=s) for s in [0, 10, 20, 30, 100, 5, 40, -1, 99]]), 0
    yield case([goblin(), PT], [op('finish', quest=GD), op('close_reward'), j(100)], [player(stages=[(G, 30)], points=12)]), 0
    yield case([goblin(), PT], [op('finish', quest=GD)], [player(stages=[(G, 30)], room=False)]), 0
    yield case([goblin(), PT], [op('finish', quest=GD), op('finish', quest=GD)], [player(stages=[(G, 30)])]), None
    yield case([goblin(), PT], [op('finish', quest=GD)], [player(stages=[(G, 100)], points=5)]), 0
    yield case([goblin(), PT], [op('start', quest=GD), j(10), op('set_stage', quest=GD, stage=20), j(20),
                                op('set_stage', quest=GD, stage=30), op('set_stage', quest=GD, stage=100),
                                op('to_string', quest=GD)]), 0
    yield case([goblin(when='scan'), PT], [op('get_quest', quest=GD), j(10)]), 0
    yield case([goblin(), PT], [op('has_requirements', quest=GD), op('is_started', quest=GD)], [player(stages=[(G, 20)])]), None

def romeo_cases():
    # RomeoJuliet (the unchanged class): the journal by the repository's stage, not the argument (0 to 70 by tens, 50
    # with and without the berries, 100; any other only the base body); the finish (nothing once completed; the
    # points line, the potion's model and the tab synchronised).
    R = 26
    RJ = 'ROMEO_JULIET'
    PT = quest('PIRATES_TREASURE', 23, 22, 2, [71, 0, 1, 4])
    j = lambda stage: op('draw_journal', quest=RJ, stage=stage)
    for stage in [0, 10, 20, 30, 40, 50, 60, 70, 100, 5, 99]:
        yield case([romeo(), PT], [j(stage)], [player(stages=[(R, stage)])]), 0 if stage in (0, 20, 50, 100) else None
    yield case([romeo(), PT], [j(50)], [player(stages=[(R, 50)], inventory={753: 1})]), 0
    yield case([romeo(), PT], [j(100)], [player(stages=[(R, 30)])]), None
    yield case([romeo(), PT], [op('finish', quest=RJ), op('close_reward'), j(100)], [player(stages=[(R, 70)], points=3)]), 0
    yield case([romeo(), PT], [op('finish', quest=RJ), op('finish', quest=RJ)], [player(stages=[(R, 70)])]), None
    yield case([romeo(), PT], [op('finish', quest=RJ)], [player(stages=[(R, 100)], points=5)]), 0
    yield case([romeo(), PT], [op('start', quest=RJ), j(10), op('set_stage', quest=RJ, stage=20), j(20),
                               op('get_config', quest=RJ, stage=10), op('get_config', quest=RJ, stage=100),
                               op('to_string', quest=RJ)]), 0
    yield case([romeo(when='scan'), PT], [op('get_quest', quest=RJ), j(10)]), None
    yield case([romeo(), PT], [op('has_requirements', quest=RJ), op('is_started', quest=RJ)], [player(stages=[(R, 20)])]), None



def arrav_cases():
    # ShieldofArrav (the unchanged class): newInstance defines its ten plugins (compile-only stand-ins, recorded by
    # definePlugins); the journal by the argument stage (0 to 70 by tens, 100; any other only the base body) with the
    # gang and mission attributes each branch reads (60: no mission, either, both; 70: Phoenix with the shield half
    # held, banked or not, Black Arm; 100: either gang); the finish (both mission attributes removed, the reward lines,
    # the crossbow's model).
    S = 29
    SA = 'SHIELD_OF_ARRAV'
    PT = quest('PIRATES_TREASURE', 23, 22, 2, [71, 0, 1, 4])
    j = lambda stage: op('draw_journal', quest=SA, stage=stage)
    for stage, sweep in [(0, 0), (10, 0), (20, 0), (30, 0), (40, 0), (50, 0), (60, 0), (70, 0), (100, 0), (5, None), (80, None)]:
        yield case([arrav(), PT], [j(stage)], [player(stages=[(S, stage)])]), sweep
    PM, BM, PG, BG = 'phoenix-mission', 'blackarm-mission', 'phoenix-gang', 'black-arm-gang'
    for attrs, sweep in [({PM: True}, 0), ({BM: True}, 0), ({PM: True, BM: True}, 0), ({PM: False, BM: True}, None)]:
        yield case([arrav(), PT], [j(60)], [player(stages=[(S, 60)], attributes=attrs)]), sweep
    for kw, sweep in [({}, 0), ({'inventory': {763: 1}}, 0), ({'bank': {763: 1}}, None), ({'inventory': {765: 1}}, None)]:
        yield case([arrav(), PT], [j(70)], [player(stages=[(S, 70)], attributes={PG: True}, **kw)]), sweep
    yield case([arrav(), PT], [j(70)], [player(stages=[(S, 70)], attributes={BG: True})]), None
    for attrs in [{PG: True}, {BG: True}, {PG: False, BG: True}]:
        yield case([arrav(), PT], [j(100)], [player(stages=[(S, 100)], attributes=attrs)]), 0
    p = player(stages=[(S, 70)], points=3, attributes={PG: True, PM: True, BM: True})
    yield case([arrav(), PT], [op('finish', quest=SA), op('close_reward'), j(100)], [p]), 0
    yield case([arrav(), PT], [op('finish', quest=SA), op('finish', quest=SA)], [player(stages=[(S, 70)])]), None
    yield case([arrav(), PT], [op('start', quest=SA), j(10), op('set_stage', quest=SA, stage=20), j(20),
                               op('get_config', quest=SA, stage=10), op('get_config', quest=SA, stage=100),
                               op('to_string', quest=SA)]), 0
    yield case([arrav(when='scan'), PT], [op('get_quest', quest=SA), j(10)]), 0
    yield case([arrav(), PT], [op('has_requirements', quest=SA), op('is_started', quest=SA)], [player(stages=[(S, 20)])]), None


def imp_cases():
    # ImpCatcher (the unchanged class): the journal by getStage(player) (0: three PacketDispatch strings; 10: all four
    # beads held through containItems, or each bead crossed out when held; anything else the completed lines); the
    # finish (unlocked, the message, the reward lines and the amulet's model, the Magic experience, Mizgog's table read
    # through RegionManager.getObject and replaced by 16170 for 80 ticks unless it is 16170, no scenery failing, the
    # amulet added or dropped where the player stands).
    I = 21
    IC = 'IMP_CATCHER'
    PT = quest('PIRATES_TREASURE', 23, 22, 2, [71, 0, 1, 4])
    j = lambda stage: op('draw_journal', quest=IC, stage=stage)
    beads = [1474, 1470, 1472, 1476]
    for stage, sweep in [(0, 0), (10, 0), (100, 0), (5, None), (-1, None), (20, None)]:
        yield case([imp(), PT], [j(stage)], [player(stages=[(I, stage)])]), sweep
    yield case([imp(), PT], [j(10)], [player(stages=[(I, 10)], inventory={b: 1 for b in beads})]), 0
    for held in [[1474], [1470], [1476], [1472], [1474, 1470, 1472]]:
        yield case([imp(), PT], [j(10)], [player(stages=[(I, 10)], inventory={b: 1 for b in held})]), None
    yield case([imp(), PT], [j(0)], [player(stages=[(I, 10)])]), None
    for scenery, room, sweep in [(16171, None, 0), (16170, None, 0), (16171, False, 0), (None, None, 0)]:
        p = player(stages=[(I, 10)], points=4, scenery=scenery, room=room, location=(3103, 3163, 2))
        yield case([imp(), PT], [op('finish', quest=IC), op('close_reward'), j(100)], [p]), sweep
    yield case([imp(), PT], [op('finish', quest=IC), op('finish', quest=IC)], [player(stages=[(I, 10)], scenery=16170)]), None
    yield case([imp(), PT], [op('start', quest=IC), j(10), op('set_stage', quest=IC, stage=100),
                             op('get_config', quest=IC, stage=10), op('get_config', quest=IC, stage=100),
                             op('to_string', quest=IC)]), 0
    yield case([imp(when='scan'), PT], [op('get_quest', quest=IC), j(10)]), 0
    yield case([imp(), PT], [op('has_requirements', quest=IC), op('is_started', quest=IC)], [player(stages=[(I, 10)])]), None


def demon(when='before'):
    return dict(kind='demon', quest='DEMON_SLAYER', when=when)


def demon_cases():
    # DemonSlayer (the unchanged class): newInstance defines its seven plugins (compile-only stand-ins) and its nested
    # CaptainRovinDialogue (compiled, never opened), recorded by definePlugins; the journal by getStage(player) (0:
    # three PacketDispatch strings; 10; 20: all three keys in the inventory, or each key through Player.hasItem (the
    # inventory, the bank, the equipment) with Traiborn's bones attribute; 30; 100; any other only the base body); the
    # finish (the reward lines, Silverlight's model, the four attributes removed, the tab synchronised).
    D = 16
    DS = 'DEMON_SLAYER'
    PT = quest('PIRATES_TREASURE', 23, 22, 2, [71, 0, 1, 4])
    j = lambda stage: op('draw_journal', quest=DS, stage=stage)
    keys = [2401, 2400, 2399]
    for stage, sweep in [(0, 0), (10, 0), (20, 0), (30, 0), (100, 0), (5, None), (-1, None), (40, None)]:
        yield case([demon(), PT], [j(stage)], [player(stages=[(D, stage)])]), sweep
    yield case([demon(), PT], [j(20)], [player(stages=[(D, 20)], inventory={k: 1 for k in keys})]), 0
    for kw, sweep in [(dict(inventory={2401: 1}), 0), (dict(bank={2400: 1}), 0), (dict(equipment={2399: 1}), 0),
                      (dict(inventory={2401: 1, 2400: 1}), None), (dict(inventory={2401: 1, 2400: 1}, bank={2399: 1}), 0),
                      (dict(attributes={'demon-slayer:traiborn': True}), 0),
                      (dict(attributes={'demon-slayer:traiborn': False}), None),
                      (dict(inventory={2401: 1, 2400: 1, 2399: 1}, attributes={'demon-slayer:traiborn': True}), None)]:
        yield case([demon(), PT], [j(20)], [player(stages=[(D, 20)], **kw)]), sweep
    yield case([demon(), PT], [j(0)], [player(stages=[(D, 30)])]), None
    attrs = {'demon-slayer:traiborn': True, 'demon-slayer:incantation': 'Aber... Gabindo... Purchai... Carlem... Camerinthum'}
    yield case([demon(), PT], [op('finish', quest=DS), op('close_reward'), j(100)],
               [player(stages=[(D, 30)], points=4, attributes=attrs)]), 0
    yield case([demon(), PT], [op('finish', quest=DS), op('finish', quest=DS)], [player(stages=[(D, 30)])]), None
    yield case([demon(), PT], [op('start', quest=DS), j(10), op('set_stage', quest=DS, stage=20), j(20),
                               op('get_config', quest=DS, stage=10), op('get_config', quest=DS, stage=100),
                               op('to_string', quest=DS)]), 0
    yield case([demon(when='scan'), PT], [op('get_quest', quest=DS), j(10)]), 0
    yield case([demon(), PT], [op('has_requirements', quest=DS), op('is_started', quest=DS)], [player(stages=[(D, 10)])]), None


def nature_cases():
    # NatureSpiritQuest (the unchanged class): the journal by the argument stage. Stage 0 reads The Restless Ghost and
    # Priest in Peril (base quests here) complete or not and the Crafting level (18 met or not) in every mix; 5 to 99
    # each band the stage reads (10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65, 70, 75 and stages between), 45 and 50
    # with the fungus placed, held or neither and the card placed or not; 100 the summary; the finish (the sickle's
    # model, the reward lines, the three skills' experience, NSUtils.cleanupAttributes' two removals) and its close.
    N = 95
    NS = 'NATURE_SPIRIT'
    G, P = 25, 99
    PIP = quest('PRIEST_IN_PERIL', 99, 98, 1, [302, 0, 1, 100])
    Q = [nature(), GHOST, PIP]
    j = lambda stage: op('draw_journal', quest=NS, stage=stage)
    FP, CP, FUNGUS = 'ns:fungus_placed', 'ns:card_placed', 2970
    for ghost_done in [False, True]:
        for pip_done in [False, True]:
            for craft in [17, 18]:
                stages = [(N, 0), (G, 100 if ghost_done else 40), (P, 100 if pip_done else 60)]
                sweep = 0 if (ghost_done and pip_done and craft == 18) or not (ghost_done or pip_done or craft == 18) else None
                yield case(Q, [j(0)], [player(stages=stages, levels={12: craft})]), sweep
    for stage in [5, 10, 14, 15, 19, 20, 24, 25, 29, 30, 34, 35, 39, 40, 44, 55, 59, 60, 64, 65, 69, 70, 74, 75, 99, 100]:
        yield case(Q, [j(stage)], [player(stages=[(N, stage)])]), 0 if stage % 5 == 0 else None
    for stage in [45, 50, 54]:
        for attrs, inventory in [(None, None), ({FP: True}, None), (None, {FUNGUS: 1}), ({FP: True, CP: True}, {FUNGUS: 1}),
                                 ({CP: True}, None), ({FP: False, CP: False}, {FUNGUS: 2})]:
            yield case(Q, [j(stage)], [player(stages=[(N, stage)], attributes=attrs, inventory=inventory)]), \
                0 if stage == 45 else None
    for stage in [-1, 101, 150]:
        yield case(Q, [j(stage)], [player(stages=[(N, stage)])]), None
    yield case(Q, [j(100)], [player(stages=[(N, 45)])]), None
    every = {FP: True, CP: True, 'ns:ghasts_killed': 3}
    yield case(Q, [op('finish', quest=NS), op('close_reward'), j(100)], [player(stages=[(N, 75)], points=5, attributes=every)]), 0
    yield case(Q, [op('finish', quest=NS), op('finish', quest=NS)], [player(stages=[(N, 75)])]), None
    yield case(Q, [op('start', quest=NS), j(10), op('set_stage', quest=NS, stage=20), j(20),
                   op('get_config', quest=NS, stage=10), op('get_config', quest=NS, stage=100), op('to_string', quest=NS)]), 0
    yield case([nature(when='scan'), GHOST, PIP], [op('get_quest', quest=NS), j(10)]), 0
    yield case(Q, [op('has_requirements', quest=NS), op('is_started', quest=NS)], [player(stages=[(N, 20)])]), None


def fenk_cases():
    # CreatureOfFenkenstrain (the unchanged class): the journal reads the repository's stage (getStage, the argument
    # shadowed) and ContentAPI getQuestStage for the start. Stage 0 reads the Crafting and Thieving static levels and
    # Priest in Peril and The Restless Ghost in every mix; 1 to 9 each band, 100 the summary, an argument that differs
    # from the stage; hasRequirements in every mix (all four read); reset (varp 399 and the eight attributes);
    # setStage and sync_tab through updateVarps (399 at 3 for stage 4, at 8 from 8); the finish and its close.
    F = 41
    CF = 'CREATURE_OF_FENKENSTRAIN'
    G, P = 25, 99
    PIP = quest('PRIEST_IN_PERIL', 99, 98, 1, [302, 0, 1, 100])
    Q = [fenk(), GHOST, PIP]
    j = lambda stage: op('draw_journal', quest=CF, stage=stage)
    for craft in [19, 20]:
        for thief in [24, 25]:
            for ghost_done in [False, True]:
                for pip_done in [False, True]:
                    stages = [(F, 0), (G, 100 if ghost_done else 4), (P, 100 if pip_done else 60)]
                    every = craft == 20 and thief == 25 and ghost_done and pip_done
                    none = craft == 19 and thief == 24 and not ghost_done and not pip_done
                    yield case(Q, [j(0), op('has_requirements', quest=CF)],
                               [player(stages=stages, levels={12: craft, 17: thief})]), 0 if every or none else None
    for stage in [1, 2, 3, 4, 5, 6, 7, 8, 9, 99, 100, 150, -1]:
        yield case(Q, [j(stage)], [player(stages=[(F, stage)])]), 0 if stage in (1, 2, 3, 4, 5, 6, 7, 8, 100) else None
    yield case(Q, [j(100)], [player(stages=[(F, 3)])]), None
    yield case(Q, [j(0)], [player(stages=[(F, 6)])]), None
    yield case(Q, [j(5)], [player(stages=[(F, 0)], levels={12: 20, 17: 25})]), None
    attrs = {k: True for k in ['quest:creatureoffenkenstrain-arms', 'quest:creatureoffenkenstrain-legs',
                               'quest:creatureoffenkenstrain-torso', 'quest:creatureoffenkenstrain-decaphead',
                               'quest:creatureoffenkenstrain-amuletonmemorial', 'quest:creatureoffenkenstrain-keyonsheddoor',
                               'quest:creatureoffenkenstrain-needle', 'quest:creatureoffenkenstrain-thread']}
    yield case(Q, [op('reset', quest=CF)], [player(stages=[(F, 5)], attributes=attrs)]), 0
    yield case(Q, [op('reset', quest=CF)], [player(stages=[(F, 0)])]), None
    for stage in [3, 4, 5, 7, 8, 9, 100]:
        yield case(Q, [op('set_stage', quest=CF, stage=stage), j(stage)], [player(stages=[(F, 1)])]), 0 if stage in (4, 8) else None
    for stage in [0, 3, 4, 5, 8, 100]:
        yield case(Q, [op('sync_tab')], [player(stages=[(F, stage)])]), 0 if stage in (4, 8) else None
    yield case(Q, [op('finish', quest=CF), op('close_reward'), j(100)], [player(stages=[(F, 8)], points=4)]), 0
    yield case(Q, [op('finish', quest=CF), op('finish', quest=CF)], [player(stages=[(F, 8)])]), None
    yield case(Q, [op('start', quest=CF), j(1), op('set_stage', quest=CF, stage=2), j(2),
                   op('get_config', quest=CF, stage=1), op('get_config', quest=CF, stage=9), op('get_config', quest=CF, stage=100),
                   op('to_string', quest=CF)]), 0
    yield case([fenk(when='scan'), GHOST, PIP], [op('get_quest', quest=CF), j(1)]), 0
    yield case(Q, [op('is_started', quest=CF)], [player(stages=[(F, 2)])]), None


def haunted_cases():
    # HauntedMine (the unchanged class): the journal by ContentAPI getQuestStage (the argument shadowed). Stage 0 reads
    # the Agility and Crafting static levels and Priest in Peril in every mix (and draws the later bands' scrolling
    # twice); 1 to 8 each band, 100 the summary, stages between and an argument that differs from the stage; reset
    # (three attributes, varbit 382 and Lair of Tarn's kill); setStage and sync_tab through updateVarps (varbit 382
    # written for every test the stage passes); the finish and its close.
    M = 73
    HM = 'HAUNTED_MINE'
    P = 99
    PIP = quest('PRIEST_IN_PERIL', 99, 98, 1, [302, 0, 1, 100])
    Q = [haunted(), PIP]
    j = lambda stage: op('draw_journal', quest=HM, stage=stage)
    for agility in [14, 15]:
        for craft in [34, 35]:
            for pip_done in [False, True]:
                stages = [(M, 0), (P, 100 if pip_done else 60)]
                every = agility == 15 and craft == 35 and pip_done
                none = agility == 14 and craft == 34 and not pip_done
                yield case(Q, [j(0)], [player(stages=stages, levels={16: agility, 12: craft})]), 0 if every or none else None
    for stage in [1, 2, 3, 4, 5, 6, 7, 8, 9, 50, 99, 100, 150, -1]:
        yield case(Q, [j(stage)], [player(stages=[(M, stage)])]), 0 if stage in (1, 2, 3, 4, 5, 6, 7, 8, 100) else None
    yield case(Q, [j(100)], [player(stages=[(M, 3)])]), None
    yield case(Q, [j(4)], [player(stages=[(M, 0)])]), None
    attrs = {'quest:hauntedmine-fungusplaced': True, 'quest:hauntedmine-cartsent': True,
             'quest:hauntedmine-keymentioned': True, 'miniquest:lairoftarn-killedtarn': True,
             'quest:hauntedmine-zealotkeyreturned': True}
    yield case(Q, [op('reset', quest=HM)], [player(stages=[(M, 100)], attributes=attrs)]), 0
    yield case(Q, [op('reset', quest=HM)], [player(stages=[(M, 0)])]), None
    for stage in [0, 1, 2, 3, 4, 5, 6, 7, 8, 100]:
        yield case(Q, [op('set_stage', quest=HM, stage=stage), j(stage)], [player(stages=[(M, 1)])]), \
            0 if stage in (0, 4, 100) else None
    for stage in [0, 2, 5, 7, 8, 100]:
        yield case(Q, [op('sync_tab')], [player(stages=[(M, stage)])]), 0 if stage in (0, 100) else None
    yield case(Q, [op('finish', quest=HM), op('close_reward'), j(100)], [player(stages=[(M, 8)], points=4)]), 0
    yield case(Q, [op('finish', quest=HM), op('finish', quest=HM)], [player(stages=[(M, 8)])]), None
    yield case(Q, [op('start', quest=HM), j(1), op('set_stage', quest=HM, stage=2), j(2),
                   op('get_config', quest=HM, stage=1), op('get_config', quest=HM, stage=11), op('get_config', quest=HM, stage=100),
                   op('to_string', quest=HM)]), 0
    yield case([haunted(when='scan'), PIP], [op('get_quest', quest=HM), j(1)]), 0
    yield case(Q, [op('has_requirements', quest=HM), op('is_started', quest=HM)], [player(stages=[(M, 2)])]), None


def tears_cases():
    # TearsOfGuthix (the unchanged class): the journal by the repository's stage (getStage, the argument shadowed) and
    # ContentAPI getQuestStage for the start. Stage 0 reads the Firemaking, Crafting and Mining static levels and the
    # quest points in every mix, then Crafting and Smithing for the advantages; 1 to 99 the story so far; 100 the
    # summary and the minigame's four branches by the companion's daysLeft (System.currentTimeMillis, redirected to the
    # case's "now", against the saved date, a Long), xpLeft (Skills.getTotalXp against the saved amount) and
    # questPointsLeft (the points against the saved points); reset (the three attributes); start, setStage, sync_tab
    # and getConfig (varbit 451: 0, 1, 2); the finish (1,000 Crafting experience) and its close.
    T = 120
    TG = 'TEARS_OF_GUTHIX'
    DATE = '/save:quest:tearsofguthix-previousdateofaccess'
    XP = '/save:quest:tearsofguthix-previousxpamount'
    QP = '/save:quest:tearsofguthix-previousquestpoints'
    DAY = 86400000
    NOW = 1700000000000
    Q = [tears(), DORIC]
    j = lambda stage: op('draw_journal', quest=TG, stage=stage)
    for fire in [48, 49]:
        for craft in [19, 20, 49]:
            for mining in [19, 20]:
                for points in [42, 43]:
                    every = fire == 49 and craft == 49 and mining == 20 and points == 43
                    none = fire == 48 and craft == 19 and mining == 19 and points == 42
                    yield case(Q, [j(0)], [player(stages=[(T, 0)], points=points,
                                                 levels={11: fire, 12: craft, 14: mining, 13: 49 if every else 1})]), \
                        0 if every or none else None
    for stage in [1, 50, 99, 100, 150, -1]:
        yield case(Q, [j(stage)], [player(stages=[(T, stage)])]), 0 if stage in (1, 100) else None
    yield case(Q, [j(100)], [player(stages=[(T, 1)])]), None
    yield case(Q, [j(1)], [player(stages=[(T, 100)])]), None
    # The minigame's branches at 100: days left (the saved date 0 to 7 days back, and ahead), the total experience
    # gained since (none, some, 100,000 and more) and the quest points gained (none, one).
    for back in [0, 1, 6, 7, 30, -1]:
        for gained in [0, 40000, 100000, 250000]:
            for qp_gained in [0, 1]:
                attrs = {DATE: NOW - back * DAY - 5, XP: 1000000, QP: 50}
                yield case(Q, [j(100)], [player(stages=[(T, 100)], points=50 + qp_gained, attributes=attrs, now=NOW,
                                                total_xp=1000000 + gained)]), \
                    0 if (back, gained, qp_gained) in ((1, 0, 0), (30, 250000, 1)) else None
    yield case(Q, [j(100)], [player(stages=[(T, 100)], now=NOW, total_xp=0)]), 0
    yield case(Q, [j(100)], [player(stages=[(T, 100)], attributes={DATE: 0}, now=3 * DAY, total_xp=500)]), None
    yield case(Q, [j(100)], [player(stages=[(T, 100)], attributes={DATE: 7}, now=NOW)]), None
    yield case(Q, [op('reset', quest=TG)], [player(stages=[(T, 100)], attributes={DATE: NOW, XP: 5, QP: 6})]), 0
    yield case(Q, [op('reset', quest=TG)], [player(stages=[(T, 0)])]), None
    for stage in [0, 1, 50, 100]:
        yield case(Q, [op('set_stage', quest=TG, stage=stage), j(stage)], [player(stages=[(T, 1)])]), \
            0 if stage in (1, 100) else None
    for stage in [0, 1, 100]:
        yield case(Q, [op('sync_tab')], [player(stages=[(T, stage)])]), 0 if stage == 100 else None
    yield case(Q, [op('finish', quest=TG), op('close_reward'), j(100)], [player(stages=[(T, 1)], points=43, now=NOW)]), 0
    yield case(Q, [op('finish', quest=TG), op('finish', quest=TG)], [player(stages=[(T, 1)])]), None
    yield case(Q, [op('start', quest=TG), j(10), op('set_stage', quest=TG, stage=1), j(1),
                   op('get_config', quest=TG, stage=0), op('get_config', quest=TG, stage=1), op('get_config', quest=TG, stage=100),
                   op('to_string', quest=TG)]), 0
    yield case([tears(when='scan'), DORIC], [op('get_quest', quest=TG), j(1)]), 0
    yield case(Q, [op('has_requirements', quest=TG), op('is_started', quest=TG)], [player(stages=[(T, 1)])]), None


def witchhouse_cases():
    # WitchsHouse (the unchanged class): the journal by the argument stage (0; any other the two struck lines, 10 the
    # garden line, 100 or more the struck ending and QUEST COMPLETE); the finish (the two reward lines through
    # PacketDispatch, the Hitpoints experience through getSkills().addExperience, closeChatbox, the ball's model).
    W = 124
    WH = 'WITCHS_HOUSE'
    j = lambda stage: op('draw_journal', quest=WH, stage=stage)
    for stage, sweep in [(0, 0), (10, 0), (100, 0), (1, None), (50, None), (101, None), (-1, None)]:
        yield case([witchhouse(), DORIC], [j(stage)], [player(stages=[(W, stage)])]), sweep
    yield case([witchhouse(), DORIC], [j(100)], [player(stages=[(W, 10)])]), None
    for room, sweep in [(None, 0), (False, None)]:
        p = player(stages=[(W, 10)], points=3, room=room)
        yield case([witchhouse(), DORIC], [op('finish', quest=WH), op('close_reward'), j(100)], [p]), sweep
    yield case([witchhouse(), DORIC], [op('finish', quest=WH), op('finish', quest=WH)], [player(stages=[(W, 10)])]), None
    yield case([witchhouse(), DORIC], [op('start', quest=WH), j(10), op('set_stage', quest=WH, stage=100),
                                       op('get_config', quest=WH, stage=0), op('get_config', quest=WH, stage=10),
                                       op('get_config', quest=WH, stage=100), op('to_string', quest=WH)]), 0
    yield case([witchhouse(when='scan'), DORIC], [op('get_quest', quest=WH), j(10)]), None
    yield case([witchhouse(), DORIC], [op('has_requirements', quest=WH), op('is_started', quest=WH)],
               [player(stages=[(W, 10)])]), None


def scorpion_cases():
    # ScorpionCatcher (the unchanged Kotlin class): the journal by the argument stage and the three caught attributes
    # (0 with the Prayer requirement read through skills.staticLevels, met or not; 10 the Seers' line; 20 with and
    # without the first scorpion; 30 and 40 by the barbarian and monk scorpions; all three caught; 100); the finish.
    S = 108
    SC = 'SCORPION_CATCHER'
    T, B, M = 'scorpion_catcher:caught_taverly', 'scorpion_catcher:caught_barb', 'scorpion_catcher:caught_monk'
    j = lambda stage: op('draw_journal', quest=SC, stage=stage)
    for levels, sweep in [(None, 0), ({5: 31}, 0), ({5: 30}, None), ({5: 99}, None)]:
        yield case([scorpion(), DORIC], [j(0)], [player(levels=levels)]), sweep
    for stage, sweep in [(10, 0), (20, 0), (30, 0), (40, 0), (100, 0), (1, None), (25, None), (35, None),
                         (99, None), (101, None), (-1, None)]:
        yield case([scorpion(), DORIC], [j(stage)], [player(stages=[(S, stage)])]), sweep
    combos = [{}, {T: True}, {B: True}, {M: True}, {T: True, B: True}, {T: True, M: True}, {B: True, M: True},
              {T: True, B: True, M: True}, {T: False, B: False, M: False}]
    for stage in [0, 10, 20, 30, 40, 100]:
        for attrs in combos:
            yield case([scorpion(), DORIC], [j(stage)], [player(stages=[(S, stage)], attributes=attrs)]), None
    for room, sweep in [(None, 0), (False, None)]:
        p = player(stages=[(S, 40)], points=3, room=room, attributes={T: True, B: True, M: True})
        yield case([scorpion(), DORIC], [op('finish', quest=SC), op('close_reward'), j(100)], [p]), sweep
    yield case([scorpion(), DORIC], [op('finish', quest=SC), op('finish', quest=SC)], [player(stages=[(S, 40)])]), None
    yield case([scorpion(), DORIC], [op('start', quest=SC), j(10), op('set_stage', quest=SC, stage=100),
                                     op('get_config', quest=SC, stage=0), op('get_config', quest=SC, stage=10),
                                     op('get_config', quest=SC, stage=100), op('to_string', quest=SC)]), 0
    yield case([scorpion(when='scan'), DORIC], [op('get_quest', quest=SC), j(10)]), None
    yield case([scorpion(), DORIC], [op('has_requirements', quest=SC), op('is_started', quest=SC)],
               [player(stages=[(S, 10)])]), None


def jungle_cases():
    # JunglePotion (the unchanged Kotlin class): the journal by the repository stage (the argument is shadowed) and the
    # api stage (0 the start; 1 to 11 each herb's lines; 100 the summary; stages between 12 and 99 only the two struck
    # lines); updateVarps through setStage and the tab's sync (varp 175 by the stage, 12 from stage 12, and
    # the villagers' varbit once complete); reset (the varbit cleared, then the tab synced); the finish.
    J = 81
    JP = 'JUNGLE_POTION'
    j = lambda stage: op('draw_journal', quest=JP, stage=stage)
    for stage in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 100]:
        yield case([jungle(), DORIC], [j(stage)], [player(stages=[(J, stage)])]), 0
    for stage in [12, 50, 99, 101, -1]:
        yield case([jungle(), DORIC], [j(stage)], [player(stages=[(J, stage)])]), None
    yield case([jungle(), DORIC], [j(5)], [player(stages=[(J, 0)])]), None
    yield case([jungle(), DORIC], [j(0)], [player(stages=[(J, 7)])]), None
    for stage in [0, 1, 11, 12, 50, 100, -1]:
        yield case([jungle(), DORIC], [op('sync_tab')], [player(stages=[(J, stage)])]), 0 if stage == 100 else None
    for stage in [0, 100]:
        yield case([jungle(), DORIC], [op('reset', quest=JP)], [player(stages=[(J, stage)])]), 0 if stage == 100 else None
    for room, sweep in [(None, 0), (False, None)]:
        p = player(stages=[(J, 11)], points=3, room=room)
        yield case([jungle(), DORIC], [op('finish', quest=JP), op('close_reward'), j(100)], [p]), sweep
    yield case([jungle(), DORIC], [op('finish', quest=JP), op('finish', quest=JP)], [player(stages=[(J, 11)])]), None
    yield case([jungle(), DORIC], [op('start', quest=JP), j(1), op('set_stage', quest=JP, stage=4), j(4),
                                   op('set_stage', quest=JP, stage=100), op('get_config', quest=JP, stage=0),
                                   op('get_config', quest=JP, stage=5), op('get_config', quest=JP, stage=100),
                                   op('to_string', quest=JP)]), 0
    yield case([jungle(when='scan'), DORIC], [op('get_quest', quest=JP), j(1)]), None
    yield case([jungle(), DORIC], [op('has_requirements', quest=JP), op('is_started', quest=JP)],
               [player(stages=[(J, 3)])]), None


def heroes_cases():
    # HeroesQuest (the unchanged class; ShieldofArrav is registered for its gang functions, the other required
    # quests base-only): the journal before it starts (the four quests and 55 points met or not, the four levels),
    # by getStage(player) while under way (the feather, the eel and the armband held or not; each gang's lines at
    # stages 1 to 6, both gangs, neither; all three items) and at 100; the finish (the line at 277:4, the battleaxe's
    # model, four reward lines, the twelve skills' experience) and its close; reset at stage 0 (five attributes removed
    # and swapGang for a Phoenix, a Black Arm and neither) and above 0; setStage, the config.
    H = 75
    HQ = 'HEROES_QUEST'
    LC = quest('LOST_CITY', 83, 82, 3, [147, 0, 1, 6])
    MC = quest('MERLINS_CRYSTAL', 87, 86, 6, [14, 0, 1, 7])
    DS = quest('DRAGON_SLAYER', 18, 17, 2, [176, 0, 1, 10])
    Q = [heroes(), arrav(), LC, MC, DS, DORIC]
    j = lambda stage: op('draw_journal', quest=HQ, stage=stage)
    done = [(29, 100), (83, 100), (87, 100), (18, 100)]
    levels = {15: 25, 14: 50, 10: 53, 7: 53}
    PG, BG = 'phoenix-gang', 'black-arm-gang'
    for stages, points, lv, sweep in [([], 0, None, 0), (done, 55, None, 0), (done, 54, levels, 0), (done[:2], 60, levels, None),
                                      (done[1:], 55, {15: 24, 14: 50, 10: 52, 7: 99}, None)]:
        yield case(Q, [j(0)], [player(stages=stages, points=points, levels=lv)]), sweep
    items = {1583: 1, 2149: 1, 1579: 1}
    for stage in [1, 2, 3, 4, 5, 6, 7, 99]:
        for attrs in [{PG: True}, {BG: True}]:
            yield case(Q, [j(stage)], [player(stages=[(H, stage)], attributes=attrs)]), 0 if stage in (4, 6) else None
    for attrs in [{}, {PG: True, BG: True}, {PG: False, BG: False}]:
        yield case(Q, [j(3)], [player(stages=[(H, 3)], attributes=attrs)]), None
    for inv in [{1583: 1}, {2149: 1}, {1579: 1}, items, {1583: 1, 2149: 1}]:
        for attrs in [{PG: True}, {BG: True}]:
            yield case(Q, [j(6)], [player(stages=[(H, 6)], attributes=attrs, inventory=inv)]), 0 if inv == items else None
    yield case(Q, [j(2)], [player(stages=[(H, 0)])]), None
    yield case(Q, [j(0)], [player(stages=[(H, 4)], attributes={PG: True})]), None
    yield case(Q, [j(100)], [player(stages=[(H, 100)])]), 0
    yield case(Q, [op('finish', quest=HQ), op('close_reward'), j(100)], [player(stages=[(H, 6)], points=55)]), 0
    yield case(Q, [op('finish', quest=HQ), op('finish', quest=HQ)], [player(stages=[(H, 6)])]), None
    every = {k: True for k in ['quest:heroesquest-gruborletsyouin', 'quest:heroesquest-griptookpapers',
                               'quest:heroesquest-gripsaidduties', 'quest:heroesquest-hasopenedbackdoor',
                               'quest:heroesquest-hasopenedchestdoor']}
    for attrs in [{PG: True}, {BG: True}, {}, {PG: False, BG: True}]:
        a = dict(every)
        a.update(attrs)
        yield case(Q, [op('reset', quest=HQ)], [player(stages=[(H, 0)], attributes=a)]), 0 if attrs == {PG: True} else None
    yield case(Q, [op('reset', quest=HQ)], [player(stages=[(H, 4)], attributes=every)]), None
    yield case(Q, [op('start', quest=HQ), j(1), op('set_stage', quest=HQ, stage=6),
                   op('get_config', quest=HQ, stage=1), op('get_config', quest=HQ, stage=100),
                   op('to_string', quest=HQ)]), 0
    yield case([heroes(when='scan'), arrav(), LC, MC, DS, DORIC], [op('get_quest', quest=HQ), j(1)]), None
    yield case(Q, [op('has_requirements', quest=HQ), op('is_started', quest=HQ)], [player(stages=[(H, 1)])]), None


def troll_cases():
    # TrollStronghold (the unchanged class): the journal before it starts (Death Plateau complete or not, the two
    # levels met or not, the all-met line), by getStage(player) while under way (the climbing boots from stage 5 or in
    # either bank, the inventory or the equipment, each `||` stopping at the first that holds; each stage's lines from
    # 1 to 11, 100); the finish (the line at 277:4, the lamp's model, three reward lines, two lamps) and its close;
    # setStage, the config.
    T = 128
    TS = 'TROLL_STRONGHOLD'
    Q = [troll(), deathplateau(), DORIC]
    j = lambda stage: op('draw_journal', quest=TS, stage=stage)
    DP = 44
    for stages, lv, sweep in [([], None, 0), ([(DP, 100)], {16: 15, 17: 30}, 0), ([(DP, 100)], {16: 14, 17: 30}, None),
                              ([(DP, 100)], {16: 15, 17: 29}, None), ([(DP, 50)], {16: 99, 17: 99}, None)]:
        yield case(Q, [j(0)], [player(stages=stages, levels=lv)]), sweep
    for stage in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 99, 100]:
        yield case(Q, [j(stage)], [player(stages=[(T, stage)])]), 0 if stage in (1, 8, 11) else None
    for where in [dict(bank={3105: 1}), dict(bank2={3105: 1}), dict(inventory={3105: 1}), dict(equipment={3105: 1}),
                  dict(bank={3105: 1}, inventory={3105: 1}), dict(bank={3106: 1})]:
        yield case(Q, [j(2)], [player(stages=[(T, 2)], **where)]), 0 if 'equipment' in where else None
    yield case(Q, [j(2)], [player(stages=[(T, 0)])]), None
    yield case(Q, [j(0)], [player(stages=[(T, 6)])]), None
    yield case(Q, [op('finish', quest=TS), op('close_reward'), j(100)], [player(stages=[(T, 11)], points=20)]), 0
    yield case(Q, [op('finish', quest=TS), op('finish', quest=TS)], [player(stages=[(T, 11)])]), None
    yield case(Q, [op('start', quest=TS), j(1), op('set_stage', quest=TS, stage=8),
                   op('get_config', quest=TS, stage=1), op('get_config', quest=TS, stage=100),
                   op('to_string', quest=TS)]), 0
    yield case([troll(when='scan'), deathplateau(), DORIC], [op('get_quest', quest=TS), j(1)]), None
    yield case(Q, [op('has_requirements', quest=TS), op('is_started', quest=TS)], [player(stages=[(T, 1)])]), None


def crest_cases():
    # FamilyCrest (the unchanged class): the journal at stage 0 (each of the four current levels met or not), each
    # stage's lines from 10 to 20 (crossed past their own stage) and 100; hasRequirements (each level short in turn,
    # all met); the finish (the cooking gauntlets' model, four reward lines, the gauntlets added or refused with the
    # error logged, the attribute) and its close; setStage, the config.
    F = 59
    FC = 'FAMILY_CREST'
    Q = [crest(), DORIC]
    j = lambda stage: op('draw_journal', quest=FC, stage=stage)
    MET = {12: 40, 13: 40, 14: 40, 6: 59}
    yield case(Q, [j(0)], [player()]), 0
    yield case(Q, [j(0)], [player(dynamic=MET)]), 0
    for skill in MET:
        short = dict(MET)
        short[skill] -= 1
        yield case(Q, [j(0), op('has_requirements', quest=FC)], [player(dynamic=short)]), None
    yield case(Q, [op('has_requirements', quest=FC)], [player(dynamic=MET)]), 0
    yield case(Q, [op('has_requirements', quest=FC)], [player(dynamic={12: 99, 13: 99, 14: 99, 6: 99})]), None
    for stage in [1, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 99, 100]:
        yield case(Q, [j(stage)], [player(stages=[(F, stage)])]), 0 if stage in (10, 15, 20, 100) else None
    yield case(Q, [op('finish', quest=FC), op('close_reward'), j(100)], [player(stages=[(F, 20)], points=20)]), 0
    yield case(Q, [op('finish', quest=FC)], [player(stages=[(F, 20)], room=False)]), 0
    yield case(Q, [op('finish', quest=FC), op('finish', quest=FC)], [player(stages=[(F, 20)])]), None
    yield case(Q, [op('start', quest=FC), j(10), op('set_stage', quest=FC, stage=17),
                   op('get_config', quest=FC, stage=1), op('get_config', quest=FC, stage=100),
                   op('to_string', quest=FC)], [player(dynamic=MET)]), 0
    yield case([crest(when='scan'), DORIC], [op('get_quest', quest=FC), j(10)]), None
    yield case(Q, [op('is_started', quest=FC), op('has_requirements', quest=FC)], [player(stages=[(F, 10)])]), None
def merlin_cases():
    # MerlinCrystal (the unchanged Java class): the journal by the argument stage (one line per stage of the switch;
    # other stages only the base body); the finish with Excalibur's model and the tab's sync; hasRequirements true;
    # newInstance's fifteen definePlugins through the scan.
    M = 87
    MC = 'MERLINS_CRYSTAL'
    j = lambda stage: op('draw_journal', quest=MC, stage=stage)
    for stage in [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 99, 100]:
        yield case([merlin(), DORIC], [j(stage)], [player(stages=[(M, stage)])]), 0
    for stage in [5, 15, 98, 101, -1]:
        yield case([merlin(), DORIC], [j(stage)], [player(stages=[(M, stage)])]), None
    yield case([merlin(), DORIC], [j(50)], [player(stages=[(M, 0)])]), None
    for room, sweep in [(None, 0), (False, None)]:
        p = player(stages=[(M, 99)], points=3, room=room)
        yield case([merlin(), DORIC], [op('finish', quest=MC), op('close_reward'), j(100)], [p]), sweep
    yield case([merlin(), DORIC], [op('finish', quest=MC), op('finish', quest=MC)], [player(stages=[(M, 99)])]), None
    yield case([merlin(), DORIC], [op('start', quest=MC), j(10), op('set_stage', quest=MC, stage=100),
                                   op('get_config', quest=MC, stage=0), op('get_config', quest=MC, stage=10),
                                   op('get_config', quest=MC, stage=100), op('to_string', quest=MC)]), 0
    yield case([merlin(when='none'), DORIC], [op('scan', quest=MC), op('get_quest', quest=MC), j(10)]), 0
    yield case([merlin(), DORIC], [op('has_requirements', quest=MC), op('is_started', quest=MC)],
               [player(stages=[(M, 10)])]), None


def hazeel_cases():
    # HazeelCult (the unchanged Kotlin class): the journal by the argument stage and the two sides' attributes
    # (carnilleanArc and mahjarratArc, each a short-circuited pair of ContentAPI getAttribute reads); the finish with its
    # reward lines, Thieving experience and coins; reset's seven removals.
    H = 74
    HC = 'HAZEEL_CULT'
    HZ, CA = '/save:quest:hazeelcult-hazeel', '/save:quest:hazeelcult-carnillean'
    j = lambda stage: op('draw_journal', quest=HC, stage=stage)
    sides = [({}, None), ({HZ: True}, None), ({CA: True}, None), ({HZ: True, CA: True}, None), ({HZ: False, CA: False}, None)]
    for stage in [0, 1, 2, 3, 4, 5, 100]:
        for k, (attrs, _) in enumerate(sides):
            sweep = 0 if k in (1, 2) else None
            yield case([hazeel(), DORIC], [j(stage)], [player(stages=[(H, stage)], attributes=attrs)]), sweep
    for stage in [6, 50, 99, 101, -1]:
        for attrs in [{HZ: True}, {CA: True}]:
            yield case([hazeel(), DORIC], [j(stage)], [player(stages=[(H, stage)], attributes=attrs)]), None
    for attrs in [{HZ: 1}, {CA: 'yes'}]:
        yield case([hazeel(), DORIC], [j(2)], [player(stages=[(H, 2)], attributes=attrs)]), None
    for room, sweep in [(None, 0), (False, None)]:
        p = player(stages=[(H, 5)], points=3, room=room, attributes={CA: True})
        yield case([hazeel(), DORIC], [op('finish', quest=HC), op('close_reward'), j(100)], [p]), sweep
    yield case([hazeel(), DORIC], [op('finish', quest=HC), op('finish', quest=HC)], [player(stages=[(H, 5)])]), None
    yield case([hazeel(), DORIC], [op('reset', quest=HC)], [player(stages=[(H, 100)], attributes={HZ: True})]), 0
    yield case([hazeel(), DORIC], [op('start', quest=HC), j(1), op('set_stage', quest=HC, stage=100),
                                   op('get_config', quest=HC, stage=0), op('get_config', quest=HC, stage=5),
                                   op('get_config', quest=HC, stage=100), op('to_string', quest=HC)]), 0
    yield case([hazeel(when='scan'), DORIC], [op('get_quest', quest=HC), j(1)]), None
    yield case([hazeel(), DORIC], [op('has_requirements', quest=HC), op('is_started', quest=HC)],
               [player(stages=[(H, 1)])]), None


def arena_cases():
    # FightArena (the unchanged Kotlin class): the journal by the argument stage (0 with the combat level read through
    # Properties.getCombatLevel, below and at 89; each section's open and strike boundaries); the finish with its four
    # reward lines, Attack and Thieving experience and coins.
    A = 61
    FA = 'FIGHT_ARENA'
    j = lambda stage: op('draw_journal', quest=FA, stage=stage)
    for combat, sweep in [(None, 0), (88, None), (89, 0), (126, None)]:
        p = player(stages=[(A, 0)])
        if combat is not None:
            p['combat'] = combat
        yield case([arena(), DORIC], [j(0)], [p]), sweep
    for stage in [10, 20, 35, 50, 60, 68, 71, 88, 91, 99, 100]:
        yield case([arena(), DORIC], [j(stage)], [player(stages=[(A, stage)])]), 0
    for stage in [1, 11, 21, 34, 40, 41, 55, 56, 67, 69, 70, 72, 73, 87, 89, 90, 98, 101, -1]:
        yield case([arena(), DORIC], [j(stage)], [player(stages=[(A, stage)])]), None
    for room, sweep in [(None, 0), (False, None)]:
        p = player(stages=[(A, 99)], points=3, room=room)
        yield case([arena(), DORIC], [op('finish', quest=FA), op('close_reward'), j(100)], [p]), sweep
    yield case([arena(), DORIC], [op('finish', quest=FA), op('finish', quest=FA)], [player(stages=[(A, 99)])]), None
    yield case([arena(), DORIC], [op('start', quest=FA), j(10), op('set_stage', quest=FA, stage=100),
                                  op('get_config', quest=FA, stage=0), op('get_config', quest=FA, stage=50),
                                  op('get_config', quest=FA, stage=100), op('to_string', quest=FA)]), 0
    yield case([arena(when='scan'), DORIC], [op('get_quest', quest=FA), j(10)]), None
    yield case([arena(), DORIC], [op('has_requirements', quest=FA), op('is_started', quest=FA)],
               [player(stages=[(A, 10)])]), None


def herder_cases():
    # SheepHerder (the unchanged Java class): the journal by the argument stage with the protective gear (the
    # inventory's, else the equipment's containsItem, short-circuited; any stage from 20 has it) and the sheep
    # attributes; the finish (five removals, then the coins added); newInstance's sixteen herder sheep and Farmer
    # Brumty through the scan.
    S = 113
    SH = 'SHEEP_HERDER'
    R, G, B, Y, ALL = ('sheep_herder:red_dead', 'sheep_herder:green_dead', 'sheep_herder:blue_dead',
                       'sheep_herder:yellow_dead', 'sheep_herder:all_dead')
    j = lambda stage: op('draw_journal', quest=SH, stage=stage)
    gear = [(None, None), ({284: 1, 285: 1}, None), ({285: 1}, None), ({284: 1}, None), (None, {284: 1, 285: 1}),
            ({285: 1}, {284: 1, 285: 1}), (None, {285: 1})]
    for stage in [0, 10, 100]:
        for k, (inventory, equipment) in enumerate(gear):
            sweep = 0 if k in (0, 4) else None
            yield case([herder(), DORIC], [j(stage)],
                       [player(stages=[(S, stage)], inventory=inventory, equipment=equipment)]), sweep
    for stage in [1, 20, 50, 99, 101, -1]:
        yield case([herder(), DORIC], [j(stage)], [player(stages=[(S, stage)])]), None
    combos = [{}, {ALL: True}, {R: True}, {G: True}, {B: True}, {Y: True}, {R: True, G: True, B: True, Y: True},
              {R: True, B: True}, {G: True, Y: True}, {ALL: False, R: False}]
    for k, attrs in enumerate(combos):
        yield case([herder(), DORIC], [j(10)], [player(stages=[(S, 10)], attributes=attrs,
                                                       inventory={284: 1, 285: 1})]), 0 if k in (1, 6) else None
    for room, sweep in [(None, 0), (False, None)]:
        p = player(stages=[(S, 10)], points=3, room=room, attributes={ALL: True})
        yield case([herder(), DORIC], [op('finish', quest=SH), op('close_reward'), j(100)], [p]), sweep
    yield case([herder(), DORIC], [op('finish', quest=SH), op('finish', quest=SH)], [player(stages=[(S, 10)])]), None
    yield case([herder(), DORIC], [op('start', quest=SH), j(10), op('set_stage', quest=SH, stage=100),
                                   op('get_config', quest=SH, stage=0), op('get_config', quest=SH, stage=10),
                                   op('get_config', quest=SH, stage=100), op('to_string', quest=SH)]), 0
    yield case([herder(when='none'), DORIC], [op('scan', quest=SH), op('get_quest', quest=SH), j(10)]), 0
    yield case([herder(), DORIC], [op('has_requirements', quest=SH), op('is_started', quest=SH)],
               [player(stages=[(S, 10)])]), None


def cases():
    for group in [base_cases, repository_cases, requirement_cases, api_cases, tab_cases, command_cases, scan_cases, cooks_cases,
                  rune_cases, wolf_cases, druidic_cases, priest_cases, prince_cases, dragon_cases, lost_cases, deathplateau_cases, plague_cases, fremennik_cases, tribe_cases, gertrude_cases,
                  desert_cases, digsite_cases, horror_cases, sheep_cases, witch_cases, doric_cases, vampire_cases, pirate_cases, ghost_cases,
                  ernest_cases, waterfall_cases, monks_cases, clock_cases, tree_cases, bkf_cases, sword_cases, romeo_cases, goblin_cases, arrav_cases,
                  witchhouse_cases, scorpion_cases, jungle_cases, nature_cases, fenk_cases, haunted_cases, tears_cases, imp_cases, demon_cases,
                  merlin_cases, hazeel_cases, arena_cases, herder_cases, heroes_cases, troll_cases, crest_cases]:
        yield from group()
