package oracle;

import content.global.skill.slayer.AberrantSpectreNPC;
import content.global.skill.slayer.BansheeNPC;
import content.global.skill.slayer.BasiliskNPC;
import content.global.skill.slayer.BugSwarmNPC;
import content.global.skill.slayer.BuglanternPlugin;
import content.global.skill.slayer.CaveHorrorNPC;
import content.global.skill.slayer.CockatriceNPC;
import content.global.skill.slayer.DustDevilNPC;
import content.global.skill.slayer.AbyssalDemonNPC;
import core.game.node.entity.Entity;
import content.global.skill.slayer.DesertLizardPlugin;
import content.global.skill.slayer.GargoyleNPC;
import content.global.skill.slayer.KuraskNPC;
import content.global.skill.slayer.Master;
import content.global.skill.slayer.RockSlug;
import content.global.skill.slayer.SlayerEquipmentFlags;
import content.global.skill.slayer.SlayerRewardPlugin;
import core.game.interaction.OptionHandler;
import content.global.skill.slayer.TurothBehavior;
import core.game.interaction.NodeUsageEvent;
import core.game.node.Node;
import core.game.node.entity.npc.AbstractNPC;
import core.game.node.item.Item;
import content.global.skill.slayer.SlayerFlags;
import content.global.skill.slayer.SlayerManager;
import content.global.skill.slayer.SlayerUtils;
import content.global.skill.slayer.Tasks;
import core.game.event.NPCKillEvent;
import core.game.node.entity.combat.BattleState;
import core.game.node.entity.combat.equipment.Ammunition;
import core.game.node.entity.combat.equipment.Weapon;
import core.game.node.entity.combat.spell.CombatSpell;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified slayer sources over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();
    private static SlayerRewardPlugin rewards;

    private static SlayerRewardPlugin rewards() {
        if (rewards == null) rewards = new SlayerRewardPlugin();
        return rewards;
    }

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        PrintStream out = new PrintStream(System.out, false, "UTF-8");
        for (String line; (line = in.readLine()) != null; ) {
            if (line.isEmpty()) continue;
            JSONObject c = (JSONObject) parser.parse(line);
            c.put("expected", run(c));
            out.println(c.toJSONString());
        }
        out.flush();
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) {
        W.state = (JSONObject) copy(c.get("state"));
        W.attributes.clear();
        if (W.state.get("attributes") != null) W.attributes.putAll((JSONObject) W.state.get("attributes"));
        W.useWith = null;
        W.hook = null;
        W.componentPlugins.clear();
        W.handlers.clear();
        W.plugins.clear();
        Object opened = W.state.get("opened");
        W.opened = opened == null ? null : new core.game.component.Component(((Number) opened).intValue());
        rewards = null;
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op));
            } catch (RuntimeException e) {
                result.put("throws", failure(e));
            }
            result.put("trace", W.trace);
            results.add(result);
        }
        return results;
    }

    private static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof IndexOutOfBoundsException) return "Index";
        if (e instanceof NumberFormatException) return "Number";
        if (e instanceof ClassCastException) return "Cast";
        return e.getClass().getName();
    }

    private static int num(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }
    private static SlayerManager manager() { return SlayerManager.getInstance(PLAYER); }

    @SuppressWarnings("unchecked")
    private static JSONArray ints(int[] values) {
        JSONArray all = new JSONArray();
        for (int v : values) all.add(v);
        return all;
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws RuntimeException {
        String kind = (String) op.get("op");
        switch (kind) {
            case "rewardsDefine":
                try { rewards().newInstance(null); } catch (Throwable t) { throw new IllegalStateException(t); }
                return null;
            case "rewardsOpen":
                rewards().open(PLAYER, new core.game.component.Component(num(op, "component")));
                return null;
            case "rewardsHandle":
                return rewards().handle(PLAYER, new core.game.component.Component(num(op, "component")), 0, num(op, "button"), 0, 0);
            case "rewardsOption": {
                OptionHandler h = (OptionHandler) W.handlers.get("npc:" + num(op, "npc") + ":option:rewards");
                return h.handle(PLAYER, null, "rewards");
            }
            case "helmCraft":
                return new SlayerRewardPlugin.SlayerHelmCraftPlugin().handle(new NodeUsageEvent(PLAYER, new Item(num(op, "used")), new Item(4551)));
            case "helmDisassemble": {
                OptionHandler h = (OptionHandler) W.handlers.get("item:13263:option:disassemble");
                return h.handle(PLAYER, new Item(13263), "disassemble");
            }
            case "set":
                W.state.putAll((JSONObject) copy(op.get("state")));
                return null;
            case "login":
                new SlayerManager(null).login(PLAYER);
                return null;
            case "parse":
                new SlayerManager(null).parsePlayer(PLAYER, (JSONObject) copy(op.get("data")));
                return null;
            case "save": {
                JSONObject root = op.containsKey("root") ? (JSONObject) copy(op.get("root")) : new JSONObject();
                new SlayerManager(null).savePlayer(PLAYER, root);
                return root.toJSONString();
            }
            case "kill":
                W.hook.process(PLAYER, new NPCKillEvent(new NPC(num(op, "npc"))));
                return null;
            case "generate":
                manager().generate(Master.valueOf((String) op.get("master")));
                return null;
            case "utilsGenerate": {
                Master master = Master.valueOf((String) op.get("master"));
                Master.Task task = SlayerUtils.INSTANCE.generate(PLAYER, master);
                return task == null ? null : (long) master.tasks.indexOf(task);
            }
            case "assign": {
                Master master = Master.valueOf((String) op.get("master"));
                SlayerUtils.INSTANCE.assign(PLAYER, master.tasks.get(num(op, "index")), master);
                return null;
            }
            case "canBeAssigned":
                return SlayerUtils.INSTANCE.canBeAssigned(PLAYER, Tasks.valueOf((String) op.get("task")));
            case "hasRequirements":
                return Master.valueOf((String) op.get("master")).hasRequirements(PLAYER);
            case "hasSameTask":
                return Master.hasSameTask(Master.valueOf((String) op.get("master")), PLAYER);
            case "pluralise":
                return SlayerUtils.pluralise((String) op.get("text"));
            case "taskName":
                return manager().getTaskName();
            case "hasStarted":
                return manager().hasStarted();
            case "hasTask":
                return manager().hasTask();
            case "isCompleted":
                return manager().isCompleted();
            case "amount":
                return manager().getAmount();
            case "activeTask": {
                Tasks t = manager().getActiveTask();
                return t == null ? null : t.name();
            }
            case "clear":
                manager().clear();
                return null;
            case "decrement":
                manager().decrementAmount(num(op, "amount"));
                return null;
            case "flag":
                return flag(manager().flags, (String) op.get("call"), op.get("arg"));
            case "state": {
                SlayerFlags f = manager().flags;
                JSONObject s = new JSONObject();
                s.put("taskFlags", f.getTaskFlags());
                s.put("rewardFlags", f.getRewardFlags());
                s.put("equipmentFlags", f.getEquipmentFlags());
                s.put("completedTasks", f.getCompletedTasks());
                s.put("taskStreak", f.getTaskStreak());
                JSONArray removed = new JSONArray();
                for (Tasks t : f.getRemoved()) removed.add(t.name());
                s.put("removed", removed);
                return s;
            }
            case "broad": {
                BattleState state = new BattleState();
                if (op.get("weapon") != null) state.weapon = new Weapon(num(op, "weapon"));
                if (op.get("ammo") != null) state.ammunition = new Ammunition(num(op, "ammo"));
                if (op.get("spell") != null) state.spell = new CombatSpell(num(op, "spell"));
                return SlayerUtils.hasBroadWeaponEquipped(PLAYER, state);
            }
            case "forId": {
                JSONArray all = new JSONArray();
                for (Object id : (JSONArray) op.get("ids")) {
                    Tasks t = Tasks.forId(((Number) id).intValue());
                    all.add(t == null ? null : t.name());
                }
                return all;
            }
            case "masterForId": {
                JSONArray all = new JSONArray();
                for (Object id : (JSONArray) op.get("ids")) {
                    Master m = Master.forId(((Number) id).intValue());
                    all.add(m == null ? null : m.name());
                }
                return all;
            }
            case "data":
                return data();
            case "equip":
                SlayerEquipmentFlags.updateFlags(PLAYER);
                return null;
            case "hasFlag":
                return hasFlag((String) op.get("call"));
            case "bonus":
                return W.bits(SlayerEquipmentFlags.getDamAccBonus(PLAYER));
            case "isSlayerEq": {
                JSONArray all = new JSONArray();
                for (Object id : (JSONArray) op.get("ids")) all.add(SlayerEquipmentFlags.INSTANCE.isSlayerEq(((Number) id).intValue()));
                return all;
            }
            case "banshee": {
                BattleState s = battle(op);
                new BansheeNPC(1612, null).getSwingHandler(true).impact(npc(op), "npc".equals(op.get("victim")) ? npc(op) : PLAYER, s);
                return hits(s);
            }
            case "bansheeAttackable":
                return new BansheeNPC(1612, null).getSwingHandler(true).isAttackable(npc(op), PLAYER).name();
            case "bansheeOnImpact": {
                BattleState s = battle(op);
                new BansheeNPC(1612, null).onImpact(s.attacker, s);
                return hits(s);
            }
            case "checkImpact": {
                BattleState s = battle(op);
                int id = num(op, "npc");
                String c = (String) op.get("class");
                AbstractNPC n = c.equals("gargoyle") ? new GargoyleNPC(id, null)
                        : c.equals("kurask") ? new KuraskNPC(id, null)
                        : new DesertLizardPlugin().new DezertLizardNPC(id, null);
                n.checkImpact(s);
                return hits(s);
            }
            case "turoth": {
                BattleState s = battle(op);
                new TurothBehavior().beforeDamageReceived(npc(op), s.attacker, s);
                return hits(s);
            }
            case "rockslugBefore": {
                BattleState s = battle(op);
                new RockSlug().beforeDamageReceived(npc(op), s.attacker, s);
                return hits(s);
            }
            case "rockslugTick":
                return new RockSlug().tick(npc(op));
            case "salt": {
                new RockSlug().defineListeners();
                Node with = "player".equals(op.get("with")) ? PLAYER : npc(op);
                return W.useWith.invoke(PLAYER, new Item(num(op, "used")), with);
            }
            case "hammerDefine":
                plugin(new GargoyleNPC());
                return null;
            case "hammer":
                return new GargoyleNPC().new RockHammerHandler().handle(new NodeUsageEvent(PLAYER, new Item(4162), npc(op)));
            case "iceDefine":
                plugin(new DesertLizardPlugin.IcecoolerPlugin());
                return null;
            case "ice":
                return new DesertLizardPlugin.IcecoolerPlugin().handle(new NodeUsageEvent(PLAYER, new Item(6696), npc(op)));
            case "monsterImpact": {
                // A class's swing handler's impact on the declared victim.
                BattleState s = battle(op);
                AbstractNPC n = monster((String) op.get("class"));
                n.getSwingHandler(true).impact(npc(op), "npc".equals(op.get("victim")) ? npc(op) : PLAYER, s);
                return hits(s);
            }
            case "monsterSwing": {
                Entity victim = "npc".equals(op.get("victim")) ? npc(op) : "player".equals(op.get("victim")) ? PLAYER : null;
                return monster((String) op.get("class")).getSwingHandler(true).swing(npc(op), victim, battle(op));
            }
            case "monsterAttackable":
                return monster((String) op.get("class")).getSwingHandler(true).isAttackable(npc(op), PLAYER).name();
            case "monsterCheckImpact": {
                BattleState s = battle(op);
                monster((String) op.get("class")).checkImpact(s);
                return hits(s);
            }
            case "sameHandler":
                return new BasiliskNPC().getSwingHandler(true) == new CockatriceNPC().getSwingHandler(false);
            case "dustDevilConstruct":
                new DustDevilNPC(1624, null);
                return null;
            case "ids":
                return ints(monster((String) op.get("class")).getIds());
            case "lanternDefine":
                plugin(new BuglanternPlugin());
                return null;
            case "lanternLight": {
                Item used = new Item(7051);
                used.slot = num(op, "slot");
                return new BuglanternPlugin().new LightLanternPlugin().handle(new NodeUsageEvent(PLAYER, used, new Item(590)));
            }
            case "lanternExtinguish": {
                OptionHandler h = (OptionHandler) W.handlers.get("item:7053:option:extinguish");
                return h.handle(PLAYER, new Item(7053), "extinguish");
            }
            case "lanternWalk":
                return ((OptionHandler) W.handlers.get("item:7053:option:extinguish")).isWalk();
            default:
                throw new IllegalArgumentException(kind);
        }
    }

    /** The class's object through its no-argument constructor (DustDevilNPC's id constructor sets the pulse's handler). */
    private static AbstractNPC monster(String c) {
        switch (c) {
            case "aberrant": return new AberrantSpectreNPC();
            case "basilisk": return new BasiliskNPC();
            case "cockatrice": return new CockatriceNPC();
            case "bugswarm": return new BugSwarmNPC();
            case "cavehorror": return new CaveHorrorNPC();
            case "dustdevil": return new DustDevilNPC();
            case "abyssal": return new AbyssalDemonNPC();
            default: throw new IllegalArgumentException(c);
        }
    }

    private static NPC npc(JSONObject op) { return new NPC(op.containsKey("npc") ? num(op, "npc") : 1612); }

    private static void plugin(core.plugin.Plugin<Object> p) {
        try { p.newInstance(null); } catch (RuntimeException e) { throw e; } catch (Throwable t) { throw new IllegalStateException(t); }
    }

    /** A battle state: the declared hits, attacker ("player", "npc" or none) and weapon, ammunition and spell. */
    private static BattleState battle(JSONObject op) {
        BattleState state = new BattleState();
        if (op.get("hit") != null) state.setEstimatedHit(num(op, "hit"));
        if (op.get("secondary") != null) state.setSecondaryHit(num(op, "secondary"));
        if ("player".equals(op.get("attacker"))) state.attacker = PLAYER;
        if ("npc".equals(op.get("attacker"))) state.attacker = new NPC(1);
        if (op.get("weapon") != null) state.weapon = new Weapon(num(op, "weapon"));
        if (op.get("ammo") != null) state.ammunition = new Ammunition(num(op, "ammo"));
        if (op.get("spell") != null) state.spell = new CombatSpell(num(op, "spell"));
        return state;
    }

    @SuppressWarnings("unchecked")
    private static JSONArray hits(BattleState s) {
        JSONArray all = new JSONArray();
        all.add(s.getEstimatedHit());
        all.add(s.getSecondaryHit());
        return all;
    }

    private static boolean hasFlag(String call) {
        switch (call) {
            case "hasNosePeg": return SlayerEquipmentFlags.hasNosePeg(PLAYER);
            case "hasEarmuffs": return SlayerEquipmentFlags.hasEarmuffs(PLAYER);
            case "hasFaceMask": return SlayerEquipmentFlags.hasFaceMask(PLAYER);
            case "hasBlackMask": return SlayerEquipmentFlags.hasBlackMask(PLAYER);
            case "hasSpinyHelmet": return SlayerEquipmentFlags.hasSpinyHelmet(PLAYER);
            case "hasWitchwoodIcon": return SlayerEquipmentFlags.hasWitchwoodIcon(PLAYER);
            case "hasMirrorShield": return SlayerEquipmentFlags.hasMirrorShield(PLAYER);
            default: throw new IllegalArgumentException(call);
        }
    }

    private static Object flag(SlayerFlags f, String call, Object arg) {
        switch (call) {
            case "getMaster": return f.getMaster().name();
            case "setMaster": f.setMaster(Master.valueOf((String) arg)); return null;
            case "getTask": return f.getTask().name();
            case "setTask": f.setTask(Tasks.valueOf((String) arg)); return null;
            case "getTaskAmount": return f.getTaskAmount();
            case "setTaskAmount": f.setTaskAmount(((Number) arg).intValue()); return null;
            case "decrementTaskAmount": f.decrementTaskAmount(((Number) arg).intValue()); return null;
            case "canEarnPoints": return f.canEarnPoints();
            case "flagCanEarnPoints": f.flagCanEarnPoints(); return null;
            case "isBroadsUnlocked": return f.isBroadsUnlocked();
            case "unlockBroads": f.unlockBroads(); return null;
            case "isRingUnlocked": return f.isRingUnlocked();
            case "unlockRing": f.unlockRing(); return null;
            case "isHelmUnlocked": return f.isHelmUnlocked();
            case "unlockHelm": f.unlockHelm(); return null;
            case "setPoints": f.setPoints(((Number) arg).intValue()); return null;
            case "getPoints": return f.getPoints();
            case "incrementPoints": f.incrementPoints(((Number) arg).intValue()); return null;
            case "clearTask": f.clearTask(); return null;
            case "hasTask": return f.hasTask();
            case "fullClear": f.fullClear(); return null;
            case "setTaskFlags": f.setTaskFlags(((Number) arg).intValue()); return null;
            case "setRewardFlags": f.setRewardFlags(((Number) arg).intValue()); return null;
            default: throw new IllegalArgumentException(call);
        }
    }

    @SuppressWarnings("unchecked")
    private static JSONObject data() {
        JSONObject all = new JSONObject();
        JSONArray tasks = new JSONArray();
        for (Tasks t : Tasks.values()) {
            JSONObject row = new JSONObject();
            row.put("name", t.name());
            row.put("combatCheck", t.combatCheck);
            row.put("ids", ints(t.getNpcs()));
            JSONArray info = new JSONArray();
            for (String s : t.getTip()) info.add(s);
            row.put("info", info);
            row.put("levelReq", t.levelReq);
            row.put("undead", t.undead);
            row.put("dragon", t.dragon);
            row.put("quest", t.questReq == null ? null : t.questReq.name());
            tasks.add(row);
        }
        all.put("tasks", tasks);
        JSONArray masters = new JSONArray();
        for (Master m : Master.values()) {
            JSONObject row = new JSONObject();
            row.put("name", m.name());
            row.put("npc", m.getNpc());
            row.put("requiredCombat", field(m, "required_combat"));
            row.put("requiredSlayer", field(m, "required_slayer"));
            row.put("range", ints(m.default_assignment_range));
            row.put("points", ints(m.getTaskPoints()));
            JSONArray list = new JSONArray();
            for (Master.Task t : m.tasks) {
                JSONArray entry = new JSONArray();
                entry.add(t.task.name());
                entry.add(t.weight);
                if (t.task_range[0] == null) entry.add(null);
                else { JSONArray r = new JSONArray(); r.add(t.task_range[0]); r.add(t.task_range[1]); entry.add(r); }
                list.add(entry);
            }
            row.put("tasks", list);
            masters.add(row);
        }
        all.put("masters", masters);
        return all;
    }

    private static int field(Master m, String name) {
        try {
            java.lang.reflect.Field f = Master.class.getDeclaredField(name);
            f.setAccessible(true);
            return f.getInt(m);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }

    /** A deep copy through the JSON text, so a case never shares state. */
    private static Object copy(Object value) {
        try {
            return new JSONParser().parse(JSONObject.toJSONString(java.util.Collections.singletonMap("v", value)).replaceFirst("^\\{\"v\":", "").replaceFirst("\\}$", ""));
        } catch (org.json.simple.parser.ParseException e) {
            throw new IllegalStateException(e);
        }
    }
}
