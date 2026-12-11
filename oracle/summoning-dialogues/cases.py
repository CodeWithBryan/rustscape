"""Designed corpus for the familiars' dialogues and option plugins."""


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def player(**extra):
    return dict(kind="player", **extra)


def requests():
    cases = []

    def case(name, nodes, ops, draws=()):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=dict(nodes=nodes, draws=list(draws)), ops=ops))

    new = lambda cls: dict(op="new", **{"class": cls})
    open_ = lambda *args: dict(op="open", args=list(args))
    handle = lambda button=1, iface=228: dict(op="handle", iface=iface, button=button)
    mine = lambda kind="familiar", id=7341, **extra: dict(kind=kind, id=id, owner="p", **extra)

    # FamiliarDialoguePlugin: each opening line, its whole conversation and the end's startFollowing.
    pet = {"p": player(familiar="f"), "f": mine("pet", 761, itemId=1555)}
    for draw in [1, 2, 3, 0, 4]:
        case(f"familiar-draw-{draw}", pet, [new("familiar"), open_("f")] + [handle() for _ in range(6)], draws=[draw])
    case("familiar-not-familiar", {"p": player(), "n": dict(kind="npc", id=761)}, [new("familiar"), open_("n")])
    case("familiar-not-owner", {"p": player(), "q": player(), "f": dict(kind="pet", id=761, owner="q", itemId=1555)},
         [new("familiar"), open_("f"), handle()])
    case("familiar-no-owner", {"p": player(), "f": dict(kind="familiar", id=761)}, [new("familiar"), open_("f")])
    case("familiar-no-args", {"p": player()}, [new("familiar"), open_()])
    case("familiar-gone-at-end", {"p": player(), "f": mine("pet", 761, itemId=1555)},
         [new("familiar"), open_("f"), handle(), handle(), handle(), handle(), handle()], draws=[1])
    case("familiar-ids", {"p": player()}, [dict(op="ids", **{"class": "familiar"})])

    # DismissDialoguePlugin: a pet, a familiar, nobody; each button.
    for name, nodes in [("pet", pet), ("familiar", {"p": player(familiar="f"), "f": mine()}), ("none", {"p": player()})]:
        case(f"dismiss-{name}-yes", nodes, [new("dismiss"), open_(), handle(1), handle(1), handle(1)])
        case(f"dismiss-{name}-no", nodes, [new("dismiss"), open_(), handle(2), handle(3)])
    case("dismiss-other-button", {"p": player(familiar="f"), "f": mine()}, [new("dismiss"), open_(), handle(3), handle(1)])
    case("dismiss-key", {"p": player()}, [dict(op="key", name="dismiss_dial"), dict(op="key", name="remote-view")])

    # The teleporting familiars: refusals, the options, chat, each teleport answer and other buttons.
    for cls, fid in [("lava", 7341), ("kyatt", 7365), ("graahk", 7363)]:
        own = {"p": player(familiar="f", summoning=66), "f": mine(id=fid)}
        case(f"{cls}-not-familiar", {"p": player(), "n": dict(kind="npc", id=fid)}, [new(cls), open_("n")])
        case(f"{cls}-not-owner", {"p": player(), "q": player(), "f": dict(kind="familiar", id=fid, owner="q")},
             [new(cls), open_("f")])
        case(f"{cls}-chat", own, [new(cls), open_("f"), handle(1)])
        case(f"{cls}-teleport", own, [new(cls), open_("f"), handle(2)])
        case(f"{cls}-too-deep", {**own, "p": player(familiar="f", teleport=False)}, [new(cls), open_("f"), handle(2)])
        case(f"{cls}-other", own, [new(cls), open_("f"), handle(3), handle(0)])
        case(f"{cls}-no-args", own, [new(cls), open_()])
        case(f"{cls}-ids", own, [dict(op="ids", **{"class": cls})])
    for draw in [0, 1, 2, 3, 4]:
        case(f"graahk-file-{draw}", {"p": player(familiar="f", summoning=67), "f": mine(id=7364)},
             [new("graahk"), open_("f"), handle(1)], draws=[draw])
    case("graahk-chat-99", {"p": player(familiar="f", summoning=99), "f": mine(id=7363)},
         [new("graahk"), open_("f"), handle(1), handle(2)], draws=[2])

    # BeaverDialogue.
    beaver = {"p": player(), "b": dict(kind="npc", id=8635)}
    case("beaver", beaver, [new("beaver"), open_("b"), handle(), handle(), handle()])
    case("beaver-familiar", {"p": player(), "b": mine(id=6808)}, [new("beaver"), open_("b"), handle()])
    case("beaver-no-args", beaver, [new("beaver"), open_()])
    case("beaver-ids", beaver, [dict(op="ids", **{"class": "beaver"})])

    # The option plugins: their registrations and handles.
    option = lambda cls, node, name: dict(op="option", node=node, option=name, **{"class": cls})
    nodes = {"p": player(room=True), "lava": mine(id=7341), "graahk": mine(id=7363), "kyatt": mine(id=7365),
             "hole": dict(kind="scenery", id=28741), "rope": dict(kind="scenery", id=28743),
             "axe": dict(kind="scenery", id=14912), "pick": dict(kind="scenery", id=14910),
             "other": dict(kind="scenery", id=14908), "npc": dict(kind="npc", id=1)}
    for cls in ["lavaOption", "graahkOption", "kyattOption"]:
        case(f"register-{cls}", nodes, [dict(op="register", **{"class": cls})])
    case("lava-option", nodes, [option("lavaOption", "lava", "interact"), option("lavaOption", "npc", "interact"),
                                option("lavaOption", "hole", "interact")])
    case("graahk-option", nodes, [option("graahkOption", "graahk", "interact"), option("graahkOption", "hole", "x")])
    case("kyatt-options", nodes, [option("kyattOption", k, "x") for k in ["kyatt", "hole", "rope", "axe", "pick",
                                                                          "other", "npc", "lava"]])
    full = {**nodes, "p": player(room=False)}
    case("kyatt-take-full", full, [option("kyattOption", "axe", "take"), option("kyattOption", "pick", "take")])

    # KittenInteractDialogue: stroke, the vermin chase (its scan, the chase and its pulse) and shoo.
    def kitten(local=(), familiar="k", kind="pet", **more):
        nodes = {"p": player(familiar=familiar, at=[3200, 3200, 0], local=list(local)) if familiar
                 else player(at=[3200, 3200, 0], local=list(local)),
                 "k": dict(kind=kind, id=761, owner="p", itemId=1555, name="Kitten", at=[3201, 3200, 0])}
        nodes.update(more)
        return nodes
    rat = lambda x, name="Giant rat": dict(kind="npc", id=86, name=name, at=[x, 3200, 0])
    k = [new("kitten"), open_()]
    case("kitten-ids", kitten(), [dict(op="ids", **{"class": "kitten"})])
    case("kitten-stroke", kitten(), k + [handle(1), handle(1), handle(1)])
    case("kitten-stroke-familiar", kitten(kind="familiar"), k + [handle(1), handle(1)])
    case("kitten-stroke-nobody", kitten(familiar=None), k + [handle(1)])
    case("kitten-chase", kitten(["k", "r"], r=rat(3203)), k + [handle(2), dict(op="pulse")])
    case("kitten-chase-rat-first", kitten(["r", "k"], r=rat(3203)), k + [handle(2), dict(op="pulse")])
    case("kitten-chase-far", kitten(["k", "r"], r=rat(3210)), k + [handle(2)])
    case("kitten-chase-eight", kitten(["r"], r=rat(3209)), k + [handle(2)])
    case("kitten-chase-seven", kitten(["r"], r=rat(3208)), k + [handle(2)])
    case("kitten-chase-far-then-near", kitten(["r", "s"], r=rat(3220), s=rat(3202)), k + [handle(2)])
    case("kitten-chase-near-then-other", kitten(["s", "k"], s=rat(3202)), k + [handle(2)])
    case("kitten-chase-capital-rat", kitten(["r"], r=rat(3202, "Rat")), k + [handle(2)])
    case("kitten-chase-pirate", kitten(["k", "r"], r=rat(3202, "Pirate")), k + [handle(2), dict(op="pulse")])
    case("kitten-chase-nothing", kitten(), k + [handle(2)])
    case("kitten-chase-nobody", kitten(["r"], familiar=None, r=rat(3202)), k + [handle(2)])
    case("kitten-chase-nobody-no-rat", kitten(["k"], familiar=None), k + [handle(2)])
    case("kitten-chase-gone-before-pulse", kitten(["r"], r=rat(3202)),
         k + [handle(2)] + k + [handle(3), handle(1), dict(op="pulse")])
    case("kitten-shoo-yes", kitten(), k + [handle(3), handle(1)])
    case("kitten-shoo-no", kitten(), k + [handle(3), handle(2)])
    case("kitten-shoo-other", kitten(), k + [handle(3), handle(3), handle(1)])
    case("kitten-shoo-familiar", kitten(kind="familiar"), k + [handle(3), handle(1)])
    case("kitten-shoo-nobody", kitten(familiar=None), k + [handle(3), handle(1)])
    case("kitten-other-button", kitten(), k + [handle(4), handle(0)])

    # MacawNPC's MacawDialogue, RemoteViewDialogue and RemoteViewer.
    macaw = {"p": player(familiar="m", at=[3200, 3200, 0]),
             "m": dict(kind="macaw", id=6851, owner="p", name="Macaw", at=[3201, 3200, 0])}
    pulse = dict(op="pulse")
    case("macaw-ids", macaw, [dict(op="ids", **{"class": "macaw"}), dict(op="ids", **{"class": "remoteView"})])
    case("macaw-register", macaw, [dict(op="register", **{"class": "macawNpc"})])
    case("macaw-chat", macaw, [new("macaw"), open_("m"), handle(1), handle(1), handle(1), handle(1)])
    case("macaw-chat-6852", {**macaw, "m": {**macaw["m"], "id": 6852}}, [new("macaw"), open_("m"), handle(1)])
    case("macaw-remote-view", macaw, [new("macaw"), open_("m"), handle(2)])
    case("macaw-withdraw", macaw, [new("macaw"), open_("m"), handle(3)])
    case("macaw-withdraw-not-burden", {"p": player(familiar="f"), "f": mine(id=7341)},
         [new("macaw"), open_("f"), handle(3)])
    case("macaw-other-button", macaw, [new("macaw"), open_("m"), handle(4), handle(0)])
    case("macaw-no-args", macaw, [new("macaw"), open_()])
    case("macaw-not-familiar", {"p": player(), "n": dict(kind="npc", id=6851)}, [new("macaw"), open_("n")])
    for button in [1, 2, 3, 4, 5]:
        case(f"remote-view-{button}", macaw, [new("remoteView"), open_("m"), handle(button), pulse, pulse])
    case("remote-view-6", macaw, [new("remoteView"), open_("m"), handle(6)])
    case("remote-view-0", macaw, [new("remoteView"), open_("m"), handle(0)])
    case("remote-view-inactive", {**macaw, "m": {**macaw["m"], "active": False}},
         [new("remoteView"), open_("m"), handle(1), pulse])
    case("remote-view-no-args", macaw, [new("remoteView"), open_()])
    case("remote-view-not-familiar", {"p": player(), "n": dict(kind="npc", id=6851)}, [new("remoteView"), open_("n")])
    return cases
