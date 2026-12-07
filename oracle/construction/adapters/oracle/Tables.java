package oracle;

import content.global.skill.construction.*;
import core.game.node.item.Item;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** Every construction enum read through its own getters. */
final class Tables {
    @SuppressWarnings("unchecked")
    static JSONArray ints(int[] values) {
        if (values == null) return null;
        JSONArray a = new JSONArray();
        for (int v : values) a.add((long) v);
        return a;
    }

    @SuppressWarnings("unchecked")
    static JSONArray items(Item[] values) {
        if (values == null) return null;
        JSONArray a = new JSONArray();
        for (Item i : values) {
            JSONArray e = new JSONArray();
            e.add((long) i.getId()); e.add((long) i.getAmount());
            a.add(e);
        }
        return a;
    }

    @SuppressWarnings("unchecked")
    static JSONArray strings(String[] values) {
        JSONArray a = new JSONArray();
        for (String s : values) a.add(s);
        return a;
    }

    @SuppressWarnings("unchecked")
    static JSONArray dump() {
        JSONObject t = new JSONObject();
        JSONArray a = new JSONArray();
        for (HouseLocation l : HouseLocation.values()) {
            JSONObject o = new JSONObject();
            o.put("name", l.name());
            o.put("displayName", l.getName());
            o.put("portalId", (long) l.getPortalId());
            o.put("exit", l.getExitLocation() == null ? null : l.getExitLocation().json());
            o.put("cost", (long) l.getCost());
            o.put("level", (long) l.getLevelRequirement());
            a.add(o);
        }
        t.put("houseLocations", a);
        a = new JSONArray();
        for (HousingStyle s : HousingStyle.values()) {
            JSONObject o = new JSONObject();
            o.put("name", s.name());
            o.put("level", (long) s.getLevel());
            o.put("cost", (long) s.getCost());
            o.put("regionId", (long) s.getRegionId());
            o.put("plane", (long) s.getPlane());
            o.put("doorId", (long) s.getDoorId());
            o.put("secondDoorId", (long) s.getSecondDoorId());
            o.put("wallId", (long) s.getWallId());
            o.put("secondWallId", (long) s.getSecondWallId());
            o.put("window", s.getWindowStyle().name());
            a.add(o);
        }
        t.put("housingStyles", a);
        a = new JSONArray();
        for (int id = 12990; id < 13100; id++) if (HousingStyle.isDungeonWall(id)) a.add((long) id);
        t.put("dungeonWalls", a);
        a = new JSONArray();
        for (CrestType c : CrestType.values()) {
            JSONObject o = new JSONObject();
            o.put("name", c.name());
            o.put("crestName", c.getCrestName());
            o.put("cost", (long) c.getCost());
            a.add(o);
        }
        t.put("crests", a);
        a = new JSONArray();
        for (RoomProperties r : RoomProperties.values()) {
            JSONObject o = new JSONObject();
            o.put("name", r.name());
            o.put("displayName", r.getName());
            o.put("cost", (long) r.getCost());
            o.put("level", (long) r.getLevel());
            o.put("z", (long) r.getZ());
            o.put("chunkX", (long) r.getChunkX());
            o.put("chunkY", (long) r.getChunkY());
            o.put("land", r.isLand());
            o.put("roof", r.isRoof());
            o.put("dungeon", r.isDungeon());
            o.put("chamber", r.isChamber());
            JSONArray spots = new JSONArray();
            for (Hotspot h : r.getHotspots()) {
                JSONArray e = new JSONArray();
                e.add(h.getHotspot().name());
                e.add((long) h.getChunkX()); e.add((long) h.getChunkY());
                e.add((long) h.getChunkX2()); e.add((long) h.getChunkY2());
                spots.add(e);
            }
            o.put("hotspots", spots);
            a.add(o);
        }
        t.put("rooms", a);
        a = new JSONArray();
        for (BuildHotspot b : BuildHotspot.values()) {
            JSONObject o = new JSONObject();
            o.put("name", b.name());
            o.put("objectId", (long) b.getObjectId());
            o.put("objectIds", ints(b.getObjectIds()));
            o.put("type", b.getType().name());
            o.put("animation", b.getBuildingAnimation() == null ? null : (long) b.getBuildingAnimation().getId());
            JSONArray decos = new JSONArray();
            for (Decoration d : b.getDecorations()) decos.add(d == null ? null : d.name());
            o.put("decorations", decos);
            BuildHotspot[] linked = BuildHotspot.getLinkedHotspots(b);
            JSONArray l = null;
            if (linked != null) { l = new JSONArray(); for (BuildHotspot x : linked) l.add(x.name()); }
            o.put("linked", l);
            a.add(o);
        }
        t.put("hotspots", a);
        a = new JSONArray();
        for (Decoration d : Decoration.values()) {
            JSONObject o = new JSONObject();
            o.put("name", d.name());
            o.put("objectId", (long) d.getObjectId());
            o.put("objectIds", ints(d.getObjectIds()));
            o.put("interfaceItem", (long) d.getInterfaceItem());
            o.put("level", (long) d.getLevel());
            o.put("experience", (long) d.getExperience());
            o.put("tools", ints(d.getTools()));
            o.put("items", items(d.getItems()));
            o.put("refundItems", items(d.getRefundItems()));
            o.put("flatpackItemId", (long) d.getFlatpackItemID());
            o.put("invisible", d.isInvisibleNode());
            o.put("reqsText", strings(d.getReqsText()));
            o.put("nailAmount", (long) d.getNailAmount());
            a.add(o);
        }
        t.put("decorations", a);
        a = new JSONArray();
        for (NailType n : NailType.values()) {
            JSONObject o = new JSONObject();
            o.put("name", n.name());
            o.put("itemId", (long) n.getItemId());
            o.put("bendRate", (long) n.getBendRate());
            a.add(o);
        }
        t.put("nails", a);
        a = new JSONArray();
        for (ServantType s : ServantType.values()) {
            JSONObject o = new JSONObject();
            o.put("name", s.name());
            o.put("npcId", (long) s.getId());
            o.put("cost", (long) s.getCost());
            o.put("capacity", (long) s.getCapacity());
            o.put("level", (long) s.getLevel());
            o.put("timer", (long) s.getTimer());
            o.put("food", items(s.getFood()));
            a.add(o);
        }
        t.put("servants", a);
        JSONArray result = new JSONArray();
        result.add(t);
        return result;
    }
}
