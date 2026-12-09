package oracle;

import content.global.skill.farming.CompostType;
import content.global.skill.farming.FarmingPatch;
import content.global.skill.farming.Patch;
import content.global.skill.farming.PatchType;
import content.global.skill.farming.Plantable;
import content.global.skill.farming.timers.CropGrowth;
import core.game.node.entity.player.Player;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified farming sources over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        PrintStream out = new PrintStream(System.out, false, "UTF-8");
        boolean first = true;
        for (String line; (line = in.readLine()) != null; ) {
            if (line.isEmpty()) continue;
            JSONObject c = (JSONObject) parser.parse(line);
            if (first) {
                // The first case declares the patch definitions every case shares.
                W.defs = (JSONObject) c.get("defs");
                first = false;
            }
            c.put("expected", run(c, parser));
            out.println(c.toJSONString());
        }
        out.flush();
    }

    private static content.global.skill.farming.FarmingPatchZone zone() {
        if (W.zone == null) W.zone = new content.global.skill.farming.FarmingPatchZone();
        return W.zone;
    }

    /** The case's zone player by index, or an NPC for "npc". */
    private static core.game.node.entity.Entity zoneEntity(JSONObject op) {
        if (op.get("npc") != null) return new core.game.node.entity.npc.NPC(num(op, "npc"));
        return W.zonePlayers.get(num(op, "player"));
    }

    private static Object copy(Object o, JSONParser parser) throws Exception {
        return parser.parse(((org.json.simple.JSONAware) o).toJSONString());
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c, JSONParser parser) throws Throwable {
        W.state = (JSONObject) copy(c.get("state"), parser);
        W.timers.clear();
        W.pulses.clear();
        W.scripts.clear();
        W.input = null;
        W.file = null;
        W.plugin = null;
        W.onHandlers.clear();
        W.registered.clear();
        W.zonePlayers.clear();
        W.zone = null;
        if (W.state.get("zone") != null)
            for (Object ignored : (JSONArray) W.state.get("zone")) W.zonePlayers.add(new Player());
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op, parser));
            } catch (Exception e) {
                result.put("throws", failure(e));
            }
            result.put("trace", W.trace);
            result.put("patches", patches());
            Object bins = bins();
            if (bins != null) result.put("bins", bins);
            Object seedlings = seedlings();
            if (seedlings != null) result.put("seedlings", seedlings);
            Object stumps = stumps();
            if (stumps != null) result.put("stumps", stumps);
            result.put("varbits", copy(W.state.get("varbits"), parser));
            results.add(result);
        }
        return results;
    }

    private static String failure(Exception e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof NumberFormatException) return "Number";
        if (e instanceof IndexOutOfBoundsException) return "Index";
        if (e instanceof ClassCastException) return "Cast";
        if (e instanceof IllegalStateException) return e.getMessage();
        return e.getClass().getName();
    }

    // Found by a scan by name, not W.timers.get(Class) or instanceof: hashing or loading the class draws identity
    // hashes, which would move the HashMap order every earlier case recorded.
    private static content.global.skill.farming.timers.SeedlingGrowth seedlingTimer() {
        for (Object t : W.timers.values()) if (t.getClass().getName().equals("content.global.skill.farming.timers.SeedlingGrowth")) return (content.global.skill.farming.timers.SeedlingGrowth) t;
        return null;
    }

    private static content.global.skill.farming.timers.StumpGrowth stumpTimer() {
        for (Object t : W.timers.values()) if (t.getClass().getName().equals("content.global.skill.farming.timers.StumpGrowth")) return (content.global.skill.farming.timers.StumpGrowth) t;
        return null;
    }

    @SuppressWarnings("unchecked")
    private static Object seedlings() {
        content.global.skill.farming.timers.SeedlingGrowth t = seedlingTimer();
        if (t == null) return null;
        JSONArray all = new JSONArray();
        for (content.global.skill.farming.Seedling s : t.getSeedlings()) {
            JSONArray r = new JSONArray();
            r.add(s.getId()); r.add(s.getTTL()); r.add(s.getSapling());
            all.add(r);
        }
        return all;
    }

    @SuppressWarnings("unchecked")
    private static Object stumps() {
        content.global.skill.farming.timers.StumpGrowth t = stumpTimer();
        if (t == null) return null;
        JSONArray all = new JSONArray();
        for (content.global.skill.farming.Stump s : t.getStumps()) {
            JSONArray r = new JSONArray();
            r.add(s.getVarbit()); r.add(s.getTTL());
            all.add(r);
        }
        return all;
    }

    /** The driver's own start of a timer: made and registered, not logged. */
    private static <T extends core.game.system.timer.RSTimer> T start(Class<T> kind) throws Exception {
        @SuppressWarnings("unchecked") T t = (T) W.timers.get(kind);
        if (t != null) return t;
        t = kind.getDeclaredConstructor().newInstance();
        W.timers.put(kind, t);
        t.onRegister(PLAYER);
        return t;
    }

    private static content.global.skill.farming.timers.Compost compost() {
        return (content.global.skill.farming.timers.Compost) W.timers.get(content.global.skill.farming.timers.Compost.class);
    }

    @SuppressWarnings("unchecked")
    private static Object bins() throws Exception {
        content.global.skill.farming.timers.Compost compost = compost();
        if (compost == null) return null;
        JSONArray all = new JSONArray();
        for (content.global.skill.farming.CompostBin b : compost.getBins()) all.add(bin(b));
        return all;
    }

    @SuppressWarnings("unchecked")
    private static JSONObject bin(content.global.skill.farming.CompostBin b) throws Exception {
        java.lang.reflect.Field field = content.global.skill.farming.CompostBin.class.getDeclaredField("items");
        field.setAccessible(true);
        JSONArray items = new JSONArray();
        for (Object i : (java.util.List<?>) field.get(b)) items.add(i);
        JSONObject f = new JSONObject();
        f.put("bin", b.getBin().ordinal());
        f.put("items", items);
        f.put("super", b.isSuperCompost());
        f.put("tomatoes", b.isTomatoes());
        f.put("closed", b.isClosed());
        f.put("finishedTime", b.getFinishedTime());
        f.put("finished", b.isFinished());
        return f;
    }

    private static Object binCall(JSONObject op) {
        content.global.skill.farming.CompostBin b = compost().getBin(content.global.skill.farming.CompostBins.valueOf((String) op.get("bin")));
        String method = (String) op.get("method");
        switch (method) {
            case "addItem": b.addItem(num(op, "arg")); return null;
            case "addItems": b.addItem(new core.game.node.item.Item(num(op, "arg"), num(op, "amount"))); return null;
            case "close": b.close(); return null;
            case "open": b.open(); return null;
            case "takeItem": { core.game.node.item.Item i = b.takeItem(); return i == null ? null : (long) i.getId(); }
            case "finish": b.finish(); return null;
            case "convert": b.convert(); return null;
            case "reset": b.reset(); return null;
            case "updateBit": b.updateBit(); return null;
            case "isReady": return b.isReady();
            case "isFull": return b.isFull();
            case "isDefaultState": return b.isDefaultState();
            case "checkSuperCompostItem": return b.checkSuperCompostItem(num(op, "arg"));
            default: throw new RuntimeException("unknown method " + method);
        }
    }

    private static CropGrowth crops() {
        return (CropGrowth) W.timers.get(CropGrowth.class);
    }

    @SuppressWarnings("unchecked")
    private static Object patches() {
        CropGrowth crops = crops();
        if (crops == null) return null;
        JSONArray all = new JSONArray();
        for (Patch p : crops.getPatches()) all.add(fields(p));
        return all;
    }

    @SuppressWarnings("unchecked")
    private static JSONObject fields(Patch p) {
        JSONObject f = new JSONObject();
        f.put("patch", p.getPatch().ordinal());
        f.put("plantable", p.getPlantable() == null ? -1 : p.getPlantable().ordinal());
        f.put("stage", p.getCurrentGrowthStage());
        f.put("diseased", p.isDiseased());
        f.put("dead", p.isDead());
        f.put("watered", p.isWatered());
        f.put("nextGrowth", p.getNextGrowth());
        f.put("harvestAmt", p.getHarvestAmt());
        f.put("checkHealth", p.isCheckHealth());
        f.put("diseaseMod", p.getDiseaseMod());
        f.put("compost", p.getCompost().ordinal());
        f.put("protectionPaid", p.getProtectionPaid());
        f.put("cropLives", p.getCropLives());
        return f;
    }

    private static int num(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op, JSONParser parser) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "data": return data();
            case "clock": W.state.put("clock", op.get("value")); return null;
            case "minute": W.state.put("minute", op.get("value")); return null;
            case "varbit": ((JSONObject) W.state.get("varbits")).put(op.get("id").toString(), op.get("value")); return null;
            case "get": {
                FarmingPatch fp = FarmingPatch.valueOf((String) op.get("patch"));
                Patch p = fp.getPatchFor(PLANTER, Boolean.TRUE.equals(op.get("add")));
                return fields(p);
            }
            case "run": return crops().run(PLAYER);
            case "register": crops().onRegister(PLAYER); return null;
            case "delay": return crops().getInitialRunDelay();
            case "save": {
                JSONObject root = new JSONObject();
                crops().save(root, PLAYER);
                return root.toJSONString();
            }
            case "load": {
                CropGrowth timer = new CropGrowth();
                W.timers.put(CropGrowth.class, timer);
                timer.parse((JSONObject) parser.parse((String) op.get("data")), PLAYER);
                if (Boolean.TRUE.equals(op.get("register"))) timer.onRegister(PLAYER);
                return null;
            }
            case "set": return set(op);
            case "call": return call(op);
            case "hold": ((JSONObject) W.state.get("held")).put(op.get("id").toString(), op.get("amount")); return null;
            case "state": W.state.put(op.get("key"), op.get("value")); return null;
            case "listen": {
                new content.global.skill.farming.UseWithPatchHandler().defineListeners();
                new content.global.skill.farming.CropHarvester().newInstance(null);
                new content.global.skill.farming.InspectionHandler().newInstance(null);
                new content.global.skill.farming.HealthChecker().newInstance(null);
                new content.global.skill.farming.FruitAndBerryPicker().newInstance(null);
                new content.global.skill.farming.FruitTreeChopper().newInstance(null);
                JSONArray r = new JSONArray();
                JSONArray used = new JSONArray();
                for (int i : W.useWithUsed) used.add(i);
                JSONArray with = new JSONArray();
                for (int i : W.useWithWith) with.add(i);
                r.add(used); r.add(with);
                return r;
            }
            case "use": return W.useWith.invoke(PLAYER, new core.game.node.item.Item(num(op, "item"), num(op, "amount")),
                    new core.game.node.scenery.Scenery(num(op, "object")));
            case "harvest": return new content.global.skill.farming.CropHarvester().handle(PLAYER, new core.game.node.scenery.Scenery(num(op, "object")), (String) op.get("option"));
            case "check": return new content.global.skill.farming.HealthChecker().handle(PLAYER, new core.game.node.scenery.Scenery(num(op, "object")), "check-health");
            case "pick": return new content.global.skill.farming.FruitAndBerryPicker().handle(PLAYER, new core.game.node.scenery.Scenery(num(op, "object")), "pick-from");
            case "chop": return new content.global.skill.farming.FruitTreeChopper().handle(PLAYER, new core.game.node.scenery.Scenery(num(op, "object")), "chop-down");
            case "inspect": return new content.global.skill.farming.InspectionHandler().handle(PLAYER, new core.game.node.scenery.Scenery(num(op, "object")), "inspect");
            case "binPulse":
            case "pulse": {
                core.game.system.task.Pulse pulse = W.pulses.get(num(op, "index"));
                boolean done = pulse.pulse();
                JSONArray r = new JSONArray();
                r.add(done); r.add(pulse.getDelay());
                return r;
            }
            case "binListen": {
                kotlin.jvm.functions.Function3<Player, core.game.node.Node, core.game.node.Node, Boolean> patch = W.useWith;
                int[] u = W.useWithUsed, w = W.useWithWith;
                new content.global.skill.farming.UseWithBinHandler().defineListeners();
                W.binUseWith = W.useWith;
                JSONArray r = new JSONArray();
                JSONArray used = new JSONArray();
                for (int i : W.useWithUsed) used.add(i);
                JSONArray with = new JSONArray();
                for (int i : W.useWithWith) with.add(i);
                r.add(used); r.add(with);
                W.useWith = patch; W.useWithUsed = u; W.useWithWith = w;
                new content.global.skill.farming.CompostBinOptionHandler().newInstance(null);
                return r;
            }
            case "binUse": return W.binUseWith.invoke(PLAYER, new core.game.node.item.Item(num(op, "item"), num(op, "amount")),
                    new core.game.node.scenery.Scenery(num(op, "object")));
            case "binOption": return new content.global.skill.farming.CompostBinOptionHandler().handle(PLAYER, new core.game.node.scenery.Scenery(num(op, "object")), (String) op.get("option"));
            case "binStart": content.global.skill.farming.CompostBins.valueOf((String) op.get("bin")).getBinForPlayer(PLAYER); return null;
            case "binCall": return binCall(op);
            case "binRun": return compost().run(PLAYER);
            case "binDelay": return compost().getInitialRunDelay();
            case "binSave": {
                JSONObject root = new JSONObject();
                compost().save(root, PLAYER);
                return root.toJSONString();
            }
            case "binLoad": {
                content.global.skill.farming.timers.Compost timer = new content.global.skill.farming.timers.Compost();
                W.timers.put(content.global.skill.farming.timers.Compost.class, timer);
                timer.parse((JSONObject) parser.parse((String) op.get("data")), PLAYER);
                timer.onRegister(PLAYER);
                return null;
            }
            case "leprechaunListen": {
                new content.global.skill.farming.ToolLeprechaunInterface().defineInterfaceListeners();
                new content.global.skill.farming.LeprechaunNoter().defineListeners();
                new content.global.skill.farming.ToolLeprechaunHandler().newInstance(null);
                return null;
            }
            case "storeOpen": return W.ifaceOpens.get(num(op, "component")).invoke(PLAYER, new core.game.component.Component(num(op, "component")));
            case "storeClose": return W.ifaceCloses.get(num(op, "component")).invoke(PLAYER, new core.game.component.Component(num(op, "component")));
            case "storeButton": return W.ifaceButtons.get(num(op, "component")).invoke(PLAYER, new core.game.component.Component(num(op, "component")),
                    num(op, "opcode"), num(op, "button"), 0, 0);
            case "storeInput": {
                Object v = op.get("value");
                if (v instanceof Number) v = ((Number) v).intValue();
                if (W.input == null) throw new IllegalStateException("no input");
                W.input.invoke(v);
                return null;
            }
            case "note": return W.useAny.invoke(PLAYER, new core.game.node.item.Item(num(op, "item"), 1), new core.game.node.entity.npc.NPC(num(op, "npc")));
            case "leprechaun": return new content.global.skill.farming.ToolLeprechaunHandler().handle(PLAYER,
                    op.get("npc") == null ? null : new core.game.node.entity.npc.NPC(num(op, "npc")), (String) op.get("option"));
            case "digOpen": {
                W.plugin = new content.global.skill.farming.DigUpPatchDialogue(PLAYER).newInstance(PLAYER);
                Patch p = FarmingPatch.valueOf((String) op.get("patch")).getPatchFor(PLAYER, true);
                boolean r = W.plugin.open(p);
                JSONArray out = new JSONArray(); out.add(r); out.add(W.plugin.stage);
                return out;
            }
            case "digHandle": {
                boolean r = W.plugin.handle(0, num(op, "button"));
                JSONArray out = new JSONArray(); out.add(r); out.add(W.plugin.stage);
                return out;
            }
            case "seedListen": {
                kotlin.jvm.functions.Function3<Player, core.game.node.Node, core.game.node.Node, Boolean> patch = W.useWith;
                int[] u = W.useWithUsed, w = W.useWithWith;
                new content.global.skill.farming.SeedlingListener().defineListeners();
                W.useWith = patch; W.useWithUsed = u; W.useWithWith = w;
                JSONArray r = new JSONArray();
                for (Object[] reg : W.registered) {
                    JSONArray used = new JSONArray();
                    for (int i : (int[]) reg[0]) used.add(i);
                    JSONArray with = new JSONArray();
                    for (int i : (int[]) reg[1]) with.add(i);
                    JSONArray pair = new JSONArray();
                    pair.add(used); pair.add(with);
                    r.add(pair);
                }
                return r;
            }
            case "seedUse": {
                @SuppressWarnings("unchecked") kotlin.jvm.functions.Function3<Player, core.game.node.Node, core.game.node.Node, Boolean> h =
                        (kotlin.jvm.functions.Function3<Player, core.game.node.Node, core.game.node.Node, Boolean>) W.registered.get(num(op, "index"))[2];
                return h.invoke(PLAYER, new core.game.node.item.Item(num(op, "item"), num(op, "amount")),
                        new core.game.node.item.Item(num(op, "other"), num(op, "otherAmount")));
            }
            case "seedling": return new content.global.skill.farming.SeedlingListener().getSeedling(num(op, "item"));
            case "seedAdd": start(content.global.skill.farming.timers.SeedlingGrowth.class).addSeedling(num(op, "item")); return null;
            case "seedTimers": {
                JSONArray r = new JSONArray();
                for (core.game.system.timer.RSTimer t : new core.game.system.timer.RSTimer[] {
                        new content.global.skill.farming.timers.SeedlingGrowth(), new content.global.skill.farming.timers.StumpGrowth()}) {
                    JSONArray row = new JSONArray();
                    row.add(t.getIdentifier()); row.add(t.getRunInterval()); row.add(t.isSoft());
                    r.add(row);
                }
                return r;
            }
            case "seedRun": return seedlingTimer().run(PLAYER);
            case "seedSave": {
                JSONObject root = new JSONObject();
                seedlingTimer().save(root, PLAYER);
                return root.toJSONString();
            }
            case "seedLoad": {
                content.global.skill.farming.timers.SeedlingGrowth timer = new content.global.skill.farming.timers.SeedlingGrowth();
                W.timers.put(content.global.skill.farming.timers.SeedlingGrowth.class, timer);
                timer.onRegister(PLAYER);
                timer.parse((JSONObject) parser.parse((String) op.get("data")), PLAYER);
                return null;
            }
            case "stumpAdd": start(content.global.skill.farming.timers.StumpGrowth.class).addStump(num(op, "varbit"), num(op, "ttl")); return null;
            case "stumpRun": return stumpTimer().run(PLAYER);
            case "stumpSave": {
                JSONObject root = new JSONObject();
                stumpTimer().save(root, PLAYER);
                return root.toJSONString();
            }
            case "stumpLoad": {
                content.global.skill.farming.timers.StumpGrowth timer = new content.global.skill.farming.timers.StumpGrowth();
                W.timers.put(content.global.skill.farming.timers.StumpGrowth.class, timer);
                timer.onRegister(PLAYER);
                timer.parse((JSONObject) parser.parse((String) op.get("data")), PLAYER);
                return null;
            }
            case "sackListen": new content.global.skill.farming.SackBasketOptionHandler().newInstance(null); return null;
            case "sack": return new content.global.skill.farming.SackBasketOptionHandler().handle(PLAYER,
                    op.get("item") == null ? null : new core.game.node.item.Item(num(op, "item"), num(op, "amount")), (String) op.get("option"));
            case "sackFor": {
                content.global.skill.farming.BasketsAndSacks b = content.global.skill.farming.BasketsAndSacks.forId(num(op, "item"));
                if (b == null) return null;
                JSONArray r = new JSONArray();
                r.add(b.name()); r.add(b.checkIsFirst(num(op, "item"))); r.add(b.checkIsLast(num(op, "item"))); r.add(b.checkWhich(num(op, "item")));
                return r;
            }
            case "payListen": new content.global.skill.farming.FarmerPayOptionHandler().defineListeners(); return null;
            case "pay": {
                kotlin.jvm.functions.Function2<Player, core.game.node.Node, Boolean> h = W.onHandlers.get((String) op.get("option"));
                return h.invoke(PLAYER, new core.game.node.entity.npc.NPC(num(op, "npc")));
            }
            case "payFile": {
                Patch p = FarmingPatch.valueOf((String) op.get("patch")).getPatchFor(PLAYER, true);
                content.global.skill.farming.FarmerPayOptionDialogue f = new content.global.skill.farming.FarmerPayOptionDialogue(p, Boolean.TRUE.equals(op.get("quick")));
                f.setPlayer(PLAYER);
                if (op.get("npc") != null) f.setNpc(new core.game.node.entity.npc.NPC(num(op, "npc")));
                W.file = f;
                return null;
            }
            case "fileHandle": {
                if (op.get("stage") != null) W.file.setStage(num(op, "stage"));
                W.file.handle(0, num(op, "button"));
                return W.file.getStage();
            }
            case "script": return W.scripts.get(num(op, "index")).invoke(num(op, "stage"));
            case "zoneBorders": {
                JSONArray all = new JSONArray();
                for (core.game.world.map.zone.ZoneBorders b : zone().defineAreaBorders()) {
                    JSONArray row = new JSONArray();
                    row.add(b.getSouthWestX()); row.add(b.getSouthWestY()); row.add(b.getNorthEastX()); row.add(b.getNorthEastY()); row.add(b.getPlane());
                    all.add(row);
                }
                return all;
            }
            case "zoneEnter": zone().areaEnter(zoneEntity(op)); return null;
            case "zoneLeave": zone().areaLeave(zoneEntity(op), Boolean.TRUE.equals(op.get("logout"))); return null;
            case "zoneTick": {
                for (int i = num(op, "times"); i > 0; i--) zone().tick();
                return null;
            }
            case "zoneMap": {
                java.lang.reflect.Field f = content.global.skill.farming.FarmingPatchZone.class.getDeclaredField("playersInZone");
                f.setAccessible(true);
                JSONArray all = new JSONArray();
                for (Map.Entry<?, ?> e : ((Map<?, ?>) f.get(zone())).entrySet()) {
                    JSONArray row = new JSONArray();
                    row.add(W.zoneIndex(e.getKey())); row.add(e.getValue());
                    all.add(row);
                }
                return all;
            }
            case "spiritFile": {
                content.global.skill.farming.FarmingPatchZone.SpiritDialogue f =
                        new content.global.skill.farming.FarmingPatchZone.SpiritDialogue(Boolean.TRUE.equals(op.get("first")));
                f.setPlayer(PLAYER);
                if (op.get("npc") != null) f.setNpc(new core.game.node.entity.npc.NPC(num(op, "npc")));
                W.file = f;
                return null;
            }
            default: throw new RuntimeException("unknown op " + kind);
        }
    }

    private static final Player PLANTER = PLAYER;

    private static Patch patch(JSONObject op) {
        return FarmingPatch.valueOf((String) op.get("patch")).getPatchFor(PLAYER, true);
    }

    private static Object set(JSONObject op) {
        Patch p = patch(op);
        JSONObject f = (JSONObject) op.get("fields");
        for (Object key : f.keySet()) {
            Object v = f.get(key);
            switch ((String) key) {
                case "plantable": p.setPlantable(v == null ? null : Plantable.valueOf((String) v)); break;
                case "stage": p.setCurrentGrowthStage(((Number) v).intValue()); break;
                case "diseased": p.setDiseased((Boolean) v); break;
                case "dead": p.setDead((Boolean) v); break;
                case "watered": p.setWatered((Boolean) v); break;
                case "nextGrowth": p.setNextGrowth(((Number) v).longValue()); break;
                case "harvestAmt": p.setHarvestAmt(((Number) v).intValue()); break;
                case "checkHealth": p.setCheckHealth((Boolean) v); break;
                case "diseaseMod": p.setDiseaseMod(((Number) v).intValue()); break;
                case "compost": p.setCompost(CompostType.valueOf((String) v)); break;
                case "protectionPaid": p.setProtectionPaid((Boolean) v); break;
                case "cropLives": p.setCropLives(((Number) v).intValue()); break;
                default: throw new RuntimeException("unknown field " + key);
            }
        }
        return null;
    }

    private static Object call(JSONObject op) {
        Patch p = patch(op);
        String method = (String) op.get("method");
        switch (method) {
            case "plant": p.plant(Plantable.valueOf((String) op.get("arg"))); return null;
            case "update": p.update(); return null;
            case "updateBit": p.updateBit(); return null;
            case "cureDisease": p.cureDisease(); return null;
            case "water": p.water(); return null;
            case "clear": p.clear(); return null;
            case "setNewHarvestAmount": p.setNewHarvestAmount(); return null;
            case "rollLivesDecrement": p.rollLivesDecrement(num(op, "level"), Boolean.TRUE.equals(op.get("magic"))); return null;
            case "regrowIfTreeStump": p.regrowIfTreeStump(); return null;
            case "setCurrentState": p.setCurrentState(num(op, "arg")); return null;
            case "setVisualState": p.setVisualState(num(op, "arg")); return null;
            case "ensureStateSanity": return p.ensureStateSanity(num(op, "arg"));
            case "isFlowerProtected": return p.isFlowerProtected();
            case "getFruitOrBerryCount": return p.getFruitOrBerryCount();
            case "getStageGrowthMinutes": return p.getStageGrowthMinutes();
            case "isWeedy": return p.isWeedy();
            case "isEmptyAndWeeded": return p.isEmptyAndWeeded();
            case "isChoppedFruitTree": return p.isChoppedFruitTree();
            case "isGrown": return p.isGrown();
            case "isCheckable": return p.isCheckable();
            case "isFertilized": return p.isFertilized();
            default: throw new RuntimeException("unknown method " + method);
        }
    }

    @SuppressWarnings("unchecked")
    private static JSONObject data() {
        JSONObject d = new JSONObject();
        JSONArray types = new JSONArray();
        for (PatchType t : PatchType.values()) {
            JSONArray row = new JSONArray();
            row.add(t.name()); row.add(t.getStageGrowthTime()); row.add(t.displayName());
            types.add(row);
        }
        d.put("patchTypes", types);
        JSONArray compost = new JSONArray();
        for (CompostType t : CompostType.values()) compost.add(t.name());
        d.put("compost", compost);
        JSONArray plantables = new JSONArray();
        for (Plantable p : Plantable.values()) {
            JSONArray row = new JSONArray();
            row.add(p.name()); row.add(p.getItemID()); row.add(p.getDisplayName()); row.add(p.getValue());
            row.add(p.getStages()); row.add(W.bits(p.getPlantingXP())); row.add(W.bits(p.getHarvestXP()));
            row.add(W.bits(p.getCheckHealthXP())); row.add(p.getRequiredLevel()); row.add(p.getApplicablePatch().name());
            row.add(p.getHarvestItem()); row.add(item(p.getProtectionItem()));
            row.add(p.getProtectionFlower() == null ? null : p.getProtectionFlower().name());
            row.add(item(p.getProtectionItemSecondary())); row.add(item(p.getProtectionItemTertiary()));
            plantables.add(row);
        }
        d.put("plantables", plantables);
        JSONArray patches = new JSONArray();
        for (FarmingPatch p : FarmingPatch.values()) {
            JSONArray row = new JSONArray();
            row.add(p.name()); row.add(p.getVarbit()); row.add(p.getType().name());
            patches.add(row);
        }
        d.put("patches", patches);
        JSONArray nodes = new JSONArray();
        nodes.addAll(FarmingPatch.Companion.getPatchNodes());
        d.put("nodes", nodes);
        JSONArray forItem = new JSONArray();
        for (Plantable p : Plantable.values()) {
            Plantable f = Plantable.forItemID(p.getItemID());
            forItem.add(f == null ? null : f.name());
        }
        d.put("forItem", forItem);
        return d;
    }

    @SuppressWarnings("unchecked")
    private static Object item(core.game.node.item.Item item) {
        if (item == null) return null;
        JSONArray row = new JSONArray();
        row.add(item.getId()); row.add(item.getAmount());
        return row;
    }
}
