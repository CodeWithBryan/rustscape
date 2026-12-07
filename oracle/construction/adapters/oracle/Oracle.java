package oracle;

import content.global.skill.construction.*;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.world.map.Location;
import core.game.world.map.RegionManager;
import java.awt.Rectangle;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified construction sources over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();

    public static void main(String[] args) throws Exception {
        JSONParser parser = new JSONParser();
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        PrintStream out = new PrintStream(System.out, false, "UTF-8");
        for (String line; (line = in.readLine()) != null; ) {
            if (line.isEmpty()) continue;
            JSONObject c = (JSONObject) parser.parse(line);
            c.put("expected", c.containsKey("tables") ? Tables.dump() : run(c));
            out.println(c.toJSONString());
        }
        out.flush();
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Exception {
        W.state = c;
        RegionManager.REGIONS.clear();
        PLAYER.resetHouse();
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("actions")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op));
            } catch (RuntimeException e) {
                result.put("throws", failure(e));
            }
            result.put("trace", W.trace);
            result.put("house", house(PLAYER.getHouseManager()));
            results.add(result);
        }
        return results;
    }

    static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof IndexOutOfBoundsException) return "Index";
        if (e instanceof ClassCastException) return "Cast";
        if (e instanceof NumberFormatException) return "NumberFormat";
        if (e instanceof IllegalArgumentException) return "IllegalArgument";
        if (e instanceof UnsupportedOperationException) throw e;
        return e.getClass().getName();
    }

    private static int n(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Exception {
        HouseManager h = PLAYER.getHouseManager();
        switch ((String) op.get("op")) {
            case "parse": {
                // The save's houseData object, parsed by json-simple as PlayerSaveParser reads it.
                Object data = new JSONParser().parse((String) op.get("data"));
                h.parse((JSONObject) data);
                return null;
            }
            case "createNewHouseAt": h.createNewHouseAt(HouseLocation.valueOf((String) op.get("location"))); return null;
            case "redecorate": h.redecorate(HousingStyle.valueOf((String) op.get("style"))); return null;
            case "setLocation": h.setLocation(HouseLocation.valueOf((String) op.get("location"))); return null;
            case "setStyle": h.setStyle(HousingStyle.valueOf((String) op.get("style"))); return null;
            case "setCrest": h.setCrest(CrestType.valueOf((String) op.get("crest"))); return null;
            case "hasHouse": return h.hasHouse();
            case "hasDungeon": return h.hasDungeon();
            case "roomAmount": return (long) h.getRoomAmount();
            case "portalAmount": return (long) h.getPortalAmount();
            case "hasRoomAt": return h.hasRoomAt(n(op, "z"), n(op, "x"), n(op, "y"));
            case "maxDimension": return (long) h.getMaximumDimension(PLAYER);
            case "maxRooms": return (long) h.getMaximumRooms(PLAYER);
            case "hasServant": return h.hasServant();
            case "isLoaded": return h.getHouseRegion() != null;
            case "enterLocation": { Location l = h.getEnterLocation(); return l == null ? null : l.json(); }
            case "boundaries": {
                Rectangle r = h.getBoundaries();
                JSONArray a = new JSONArray();
                a.add((long) r.x); a.add((long) r.y); a.add((long) r.width); a.add((long) r.height);
                return a;
            }
            case "locationLevel": return HouseLocation.valueOf((String) op.get("location")).hasLevel(PLAYER);
            case "styleLevel": return HousingStyle.valueOf((String) op.get("style")).hasLevel(PLAYER);
            case "createRoom": {
                Room room = Room.create(PLAYER, RoomProperties.valueOf((String) op.get("room")));
                h.getRooms()[n(op, "z")][n(op, "x")][n(op, "y")] = room;
                return null;
            }
            default: throw new IllegalStateException("unknown op " + op.get("op"));
        }
    }

    @SuppressWarnings("unchecked")
    static JSONObject house(HouseManager h) {
        JSONObject o = new JSONObject();
        o.put("location", h.getLocation() == null ? null : h.getLocation().name());
        o.put("style", h.getStyle() == null ? null : h.getStyle().name());
        o.put("crest", h.getCrest() == null ? null : h.getCrest().name());
        o.put("hasDungeon", h.hasDungeon());
        o.put("buildingMode", h.isBuildingMode());
        o.put("locked", h.isLocked());
        Servant s = h.getServant();
        if (s != null) {
            JSONObject so = new JSONObject();
            so.put("type", s.getType().name());
            so.put("uses", (long) s.getUses());
            Item item = s.getItem();
            if (item != null) {
                JSONArray ia = new JSONArray();
                ia.add((long) item.getId()); ia.add((long) item.getAmount());
                so.put("item", ia);
            }
            so.put("greet", s.isGreet());
            o.put("servant", so);
        }
        JSONArray rooms = new JSONArray();
        Room[][][] all = h.getRooms();
        for (int z = 0; z < all.length; z++) for (int x = 0; x < all[z].length; x++) for (int y = 0; y < all[z][x].length; y++) {
            Room r = all[z][x][y];
            if (r == null) continue;
            JSONObject ro = new JSONObject();
            JSONArray at = new JSONArray();
            at.add((long) z); at.add((long) x); at.add((long) y);
            ro.put("at", at);
            ro.put("properties", r.getProperties().name());
            ro.put("rotation", r.getRotation().name());
            ro.put("chunk", r.getChunk() == null ? null : r.getChunk().json());
            JSONArray spots = new JSONArray();
            if (r.getHotspots() != null) for (Hotspot spot : r.getHotspots()) spots.add((long) spot.getDecorationIndex());
            ro.put("hotspots", r.getHotspots() == null ? null : spots);
            rooms.add(ro);
        }
        o.put("rooms", rooms);
        return o;
    }
}
