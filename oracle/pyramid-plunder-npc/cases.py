"""Designed corpus for Pyramid Plunder's attackers: the spawn, the tick's branches, isAttackable, the multi rule and inactivity."""


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


AT = [1927, 4477, 0]
NEXT = [1928, 4477, 0]
KINDS = ["mummy", "swarm"]
STYLES = [None, "MELEE", "RANGE", "MAGIC"]


def o(op, **kw):
    return dict(op=op, **kw)


def s(**kw):
    return o("set", state=kw)


def players(at=AT, active=True, chatbox=False, other_active=True, other_chatbox=True):
    return {"p": dict(at=list(at), active=active, chatbox=chatbox),
            "other": dict(at=[1930, 4480, 0], active=other_active, chatbox=other_chatbox)}


def npc(locked=False, pulse=True, attacking=True, attackable=True):
    return dict(locked=locked, pulse=pulse, attacking=attacking, attackable=attackable)


def state(ticks=100, seed=1, spawn=NEXT, **kw):
    return dict(ticks=ticks, seed=seed, spawn=None if spawn is None else list(spawn), npc=npc(**kw), players=players())


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    for kind in KINDS:
        spawn = o("spawn", kind=kind)
        # The spawn with and without a spawn location, at several clocks (endTime saturates near the top).
        for ticks in [0, 1, 100, 5000, 2147481981, 2147481982, 2147483000, 2147483647]:
            case(f"{kind}-spawn-{ticks}", [spawn], ticks=ticks)
        case(f"{kind}-spawn-nowhere", [spawn, o("tick")], spawn=None)
        case(f"{kind}-spawn-on-player", [spawn, o("tick")], spawn=AT)
        # The time limit: endTime = ticks + 1666.
        for later in [1765, 1766, 1767, 1800, 100000]:
            case(f"{kind}-time-{later}", [spawn, s(ticks=later), o("tick")], ticks=100)
        # The dialogue player, by movement lock: none, the target, another player; active or not, chatbox or not.
        for locked in [False, True]:
            for who in [None, "p", "other"]:
                for active in [True, False]:
                    for chatbox in [True, False]:
                        if who is None and not (active and chatbox):
                            continue
                        world = players(active=True, chatbox=chatbox if who == "p" else False,
                                        other_active=active, other_chatbox=chatbox)
                        if who == "p":
                            world["p"]["active"] = active
                        name = f"{kind}-dialogue-{who}-{'locked' if locked else 'free'}-{int(active)}{int(chatbox)}"
                        case(name, [spawn, o("set", state=dict(players=world, npc=npc(locked=locked)), dialogue=who),
                                    o("tick"), o("tick")])
        # The player leaving: inactive, too far (Euclidean 10), another plane.
        for at in [[1927, 4477, 0], [1933, 4485, 0], [1934, 4485, 0], [1937, 4477, 0], [1938, 4477, 0],
                   [1928, 4477, 1], [1928, 4467, 0], [1918, 4469, 0], [1920, 4470, 0]]:
            case(f"{kind}-player-at-{at[0]}-{at[1]}-{at[2]}",
                 [spawn, s(players=players(at=at)), o("tick")])
        case(f"{kind}-player-inactive", [spawn, s(players=players(active=False)), o("tick")])
        # The follow when no pulse runs, the attack when not attacking.
        for pulse in [True, False]:
            for attacking in [True, False]:
                case(f"{kind}-pulse{int(pulse)}-attacking{int(attacking)}",
                     [spawn, s(npc=npc(pulse=pulse, attacking=attacking)), o("tick"), o("tick")])
        # The taunt roll over many ticks and seeds.
        for seed in range(1, 25):
            case(f"{kind}-taunts-{seed}", [spawn] + [o("tick")] * 12, seed=seed * 7919)
        # isAttackable: the target, another player, another NPC; every style; message or not.
        for by in ["p", "other", "other-npc"]:
            for style in STYLES:
                for message in [True, False]:
                    for answer in [True, False]:
                        case(f"{kind}-attackable-{by}-{style}-{int(message)}-{int(answer)}",
                             [spawn, s(npc=npc(attackable=answer)), o("attackable", by=by, style=style, message=message)])
        for victim in ["p", "other", "other-npc"]:
            case(f"{kind}-multi-{victim}", [spawn, o("multi", victim=victim)])
        case(f"{kind}-inactivity", [spawn, o("inactivity"), o("tick")])
        # Everything at once: a locked NPC with no pulse, not attacking, past its time, its player gone.
        case(f"{kind}-everything", [spawn, s(ticks=4000, players=players(active=False),
                                             npc=npc(locked=True, pulse=False, attacking=False)), o("tick")])
    return cases
