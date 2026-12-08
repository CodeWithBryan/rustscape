"""Designed construction corpus: the tables, and HouseManager's data over save JSON and the estate agent's calls."""
import json

CONSTRUCTION = 22
LOCATIONS = ["NOWHERE", "RIMMINGTON", "TAVERLY", "POLLNIVNEACH", "RELLEKKA", "BRIMHAVEN", "YANILLE"]
STYLES = ["BASIC_WOOD", "BASIC_STONE", "WHITEWASHED_STONE", "FREMENNIK_STYLE_WOOD", "TROPICAL_WOOD", "FANCY_STONE"]
QUERIES = [dict(op="hasHouse"), dict(op="hasDungeon"), dict(op="roomAmount"), dict(op="portalAmount"),
           dict(op="boundaries"), dict(op="hasServant"), dict(op="isLoaded"), dict(op="enterLocation")]


def room(z, x, y, properties, rotation=0, hotspots=()):
    return dict(z=str(z), x=str(x), y=str(y), properties=str(properties), rotation=str(rotation),
                hotspots=[dict(hotspotIndex=str(i), decorationIndex=str(d)) for i, d in hotspots])


def save(location=1, style=0, crest=16, rooms=(), servant=None, drop=(), **extra):
    data = dict(location=str(location), style=str(style), crest=str(crest), rooms=list(rooms))
    if servant is not None:
        data["servant"] = servant
    data.update(extra)
    for key in drop:
        data.pop(key)
    return json.dumps(data)


def parse(text):
    return dict(op="parse", data=text)


def case(actions, levels=None):
    c = dict(actions=actions)
    if levels is not None:
        c["levels"] = {str(CONSTRUCTION): levels}
    return c


STARTER = [room(0, 4, 3, 1, 0, [(0, 0)])]
PARLOUR = room(0, 4, 4, 0, 0, [(0, 2), (33, 1), (34, 0), (37, 0)])
# Every room type once, on planes 0-2, and the dungeon.
EVERY = [room(z, x, y, p, r) for p, (z, x, y, r) in enumerate([
    (0, 0, 0, 0), (0, 1, 0, 1), (0, 2, 0, 2), (0, 3, 0, 3), (0, 4, 0, 4), (0, 5, 0, 5), (0, 6, 0, 6), (0, 7, 0, 7),
    (0, 0, 1, 0), (0, 1, 1, 1), (0, 2, 1, 2), (0, 3, 1, 3), (0, 4, 1, 0), (0, 5, 1, 1), (0, 6, 1, 2), (0, 7, 1, 3),
    (1, 0, 2, 0), (1, 1, 2, 1), (1, 2, 2, 2), (1, 3, 2, 3), (2, 4, 2, 0), (2, 5, 2, 1), (3, 6, 2, 2), (3, 7, 2, 3),
    (3, 0, 3, 0), (3, 1, 3, 1), (3, 2, 3, 2), (3, 3, 3, 3), (2, 4, 3, 0), (2, 5, 3, 1), (2, 6, 3, 2), (2, 7, 3, 3),
    (1, 0, 4, 0), (1, 1, 4, 1), (1, 2, 4, 2), (1, 3, 4, 3), (1, 4, 4, 0), (1, 5, 4, 1), (1, 6, 4, 2), (1, 7, 4, 3)])]


def house_cases():
    out = []
    # A new manager: the defaults and every query.
    out.append(case(QUERIES + [dict(op="maxDimension"), dict(op="maxRooms")]))
    # Buying the starter house, as the estate agent does, then every query.
    out.append(case([dict(op="createNewHouseAt", location="RIMMINGTON")] + QUERIES))
    # Buying again after moving and redecorating: the rooms are cleared and the style reset.
    out.append(case([dict(op="createNewHouseAt", location="TAVERLY"), dict(op="redecorate", style="FANCY_STONE"),
                     dict(op="createRoom", room="PARLOUR", z=0, x=4, y=4), dict(op="roomAmount"),
                     dict(op="createNewHouseAt", location="YANILLE"), dict(op="roomAmount")] + QUERIES))
    # Every location and style through the setters, redecorating every room of a loaded house.
    for name in LOCATIONS:
        out.append(case([dict(op="setLocation", location=name), dict(op="hasHouse")]))
    out.append(case([parse(save(rooms=EVERY))] + [dict(op="redecorate", style=s) for s in STYLES] + QUERIES))
    out.append(case([dict(op="setStyle", style="TROPICAL_WOOD"), dict(op="createNewHouseAt", location="RIMMINGTON")]))
    out.append(case([dict(op="setCrest", crest=c) for c in ["ARRAV", "VARROCK", "NULL"]]))
    # Levels: every threshold of getMaximumDimension, getMaximumRooms and the location and style requirements.
    for level in [1, 9, 10, 14, 15, 20, 29, 30, 40, 44, 45, 49, 50, 55, 56, 59, 60, 62, 68, 74, 80, 86, 92, 96, 98, 99]:
        out.append(case([dict(op="maxDimension"), dict(op="maxRooms")]
                        + [dict(op="locationLevel", location=n) for n in LOCATIONS]
                        + [dict(op="styleLevel", style=s) for s in STYLES], levels=level))
    # Saves: the starter house, a parlour with furniture, every room type, the crest default, servants.
    out.append(case([parse(save(rooms=STARTER))] + QUERIES))
    out.append(case([parse(save(location=6, style=5, crest=3, rooms=STARTER + [PARLOUR]))] + QUERIES
                    + [dict(op="hasRoomAt", z=0, x=x, y=y) for x, y in [(4, 3), (4, 4), (4, 5), (0, 0)]]))
    out.append(case([parse(save(rooms=EVERY))] + QUERIES
                    + [dict(op="hasRoomAt", z=z, x=x, y=y) for z, x, y in [(1, 0, 2), (2, 4, 2), (3, 6, 2), (1, 7, 4)]]))
    out.append(case([parse(save(rooms=STARTER, drop=["crest"]))] + QUERIES))
    out.append(case([parse(save(rooms=STARTER, servant=dict(type="3", uses="7", greet=True)))] + QUERIES))
    out.append(case([parse(save(rooms=STARTER, servant=dict(type="5", uses="0", item=dict(id="8778", amount="24"), greet=False)))]))
    out.append(case([parse(save(location=0, rooms=[]))] + QUERIES))
    # Two portals, a garden without one, a formal garden, a portal-less centrepiece.
    gardens = [room(0, 1, 1, 1, 0, [(0, 0)]), room(0, 6, 6, 1, 0, [(0, 2)]), room(0, 2, 6, 15, 0, [(0, 0)]),
               room(0, 5, 1, 14, 0, [(0, 0)]), room(0, 3, 3, 14, 0, [(0, 1)]), room(1, 1, 1, 1, 0, [(0, 0)])]
    out.append(case([parse(save(rooms=gardens))] + QUERIES))
    # Parsing twice keeps the earlier rooms and the dungeon flag.
    out.append(case([parse(save(rooms=[room(3, 2, 2, 22)])), parse(save(rooms=STARTER))] + QUERIES))
    # Malformed saves: each fails where the original does, keeping what it set before.
    bad = [
        save(drop=["location"]), save(drop=["style"]), save(drop=["rooms"]), save(location="x"), save(location=7),
        save(location=-1), save(style=6), save(crest=17), save(crest="a"),
        save(rooms=[room(0, 4, 3, 99)]), save(rooms=[room(4, 0, 0, 1)]), save(rooms=[room(0, 8, 0, 1)]),
        save(rooms=[room(0, 4, 3, 1, 9)]), save(rooms=STARTER + [room(0, 1, 1, 1, 0, [(7, 0)])]),
        save(rooms=[room(0, 4, 3, 1, 0, [(0, "q")])]),
        save(rooms=STARTER, servant=dict(type="6", uses="1", greet=True)),
        save(rooms=STARTER, servant=dict(type="1", uses="1")),
        save(rooms=STARTER, servant=dict(type="1", uses="1", greet="true")),
        save(rooms=STARTER, servant=dict(type="1", uses="1", item=dict(id="1"), greet=True)),
        json.dumps(dict(location="1", style="0", rooms=[dict(z="0", x="1", y="1", properties="1", rotation="0")])),
        json.dumps(dict(location="1", style="0", rooms=[dict(z="0", x="1", y="1", rotation="0", hotspots=[])])),
        json.dumps(dict(location="1", style="0", rooms=["room"])),
        json.dumps(dict(location="1", style="0", rooms=dict())),
        json.dumps(dict(location=1, style=0.0, rooms=[])),
        json.dumps(dict(location="1", style="0", rooms=[room(3, 1, 1, 22), room(0, 1, 1, 77)])),
    ]
    for text in bad:
        out.append(case([parse(text)] + QUERIES))
    return out


def requests():
    cases = [dict(tables=True)] + house_cases()
    for number, c in enumerate(cases):
        c["id"] = number
    return cases


def census(out):
    kinds = {}
    for c in out:
        if "tables" in c:
            kinds["tables"] = 1
            continue
        for op, result in zip(c["actions"], c["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
