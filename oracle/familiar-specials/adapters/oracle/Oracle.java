package oracle;

import content.global.skill.summoning.familiar.*;
import core.game.activity.CutscenePlugin;
import core.game.dialogue.DialoguePlugin;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.entity.skill.SkillBonus;
import core.game.system.task.Pulse;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified familiar classes over the recording world, one JSON case per line. */
public final class Oracle {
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

    /** The class's no-argument constructor (owner null), as the class scan makes it. */
    private static Familiar prototype(String name) {
        MinotaurFamiliarNPC minotaurs = new MinotaurFamiliarNPC();
        CockatriceFamiliarNPC cockatrices = new CockatriceFamiliarNPC();
        VoidFamiliarNPC voids = new VoidFamiliarNPC();
        switch (name) {
            case "SpiritWolfNPC": return new SpiritWolfNPC();
            case "DreadfowlNPC": return new DreadfowlNPC();
            case "IronTitanNPC": return new IronTitanNPC();
            case "SteelTitanNPC": return new SteelTitanNPC();
            case "ThornySnailNPC": return new ThornySnailNPC();
            case "ArcticBearNPC": return new ArcticBearNPC();
            case "SpiritJellyNPC": return new SpiritJellyNPC();
            case "SpiritLarupiaNPC": return new SpiritLarupiaNPC();
            case "BronzeMinotaurNPC": return minotaurs.new BronzeMinotaurNPC();
            case "IronMinotaurNPC": return minotaurs.new IronMinotaurNPC();
            case "SteelMinotaurNPC": return minotaurs.new SteelMinotaurNPC();
            case "MithrilMinotaurNPC": return minotaurs.new MithrilMinotaurNPC();
            case "AdamantMinotaurNPC": return minotaurs.new AdamantMinotaurNPC();
            case "RuneMinotaurNPC": return minotaurs.new RuneMinotaurNPC();
            case "AlbinoRatNPC": return new AlbinoRatNPC();
            case "GraniteCrabNPC": return new GraniteCrabNPC();
            case "GraniteLobsterNPC": return new GraniteLobsterNPC();
            case "IbisNPC": return new IbisNPC();
            case "MagpieNPC": return new MagpieNPC();
            case "EvilTurnipNPC": return new EvilTurnipNPC();
            case "SpiritKyattNPC": return new SpiritKyattNPC();
            case "AbyssalLurkerNPC": return new AbyssalLurkerNPC();
            case "AbyssalParasiteNPC": return new AbyssalParasiteNPC();
            case "BarkerToadNPC": return new BarkerToadNPC();
            case "BullAntNPC": return new BullAntNPC();
            case "SpiritTerrorbirdNPC": return new SpiritTerrorbirdNPC();
            case "WarTortoiseNPC": return new WarTortoiseNPC();
            case "SpiritKalphiteNPC": return new SpiritKalphiteNPC();
            case "KaramthulhuOverlordNPC": return new KaramthulhuOverlordNPC();
            case "LavaTitanNPC": return new LavaTitanNPC();
            case "PrayingMantisNPC": return new PrayingMantisNPC();
            case "SpiritDagannothNPC": return new SpiritDagannothNPC();
            case "SwampTitanNPC": return new SwampTitanNPC();
            case "TalonBeastNPC": return new TalonBeastNPC();
            case "GiantEntNPC": return new GiantEntNPC();
            case "ObsidianGolemNPC": return new ObsidianGolemNPC();
            case "WolpertingerNPC": return new WolpertingerNPC();
            case "FireTitanNPC": return new FireTitanNPC();
            case "IceTitanNPC": return new IceTitanNPC();
            case "MossTitanNPC": return new MossTitanNPC();
            case "GeyserTitanNPC": return new GeyserTitanNPC();
            case "HoneyBadgerNPC": return new HoneyBadgerNPC();
            case "VampireBatNPC": return new VampireBatNPC();
            case "SpiritMosquitoNPC": return new SpiritMosquitoNPC();
            case "DesertWyrmNPC": return new DesertWyrmNPC();
            case "StrangerPlantNPC": return new StrangerPlantNPC();
            case "BloatedLeechNPC": return new BloatedLeechNPC();
            case "UnicornStallionNPC": return new UnicornStallionNPC();
            case "SpiritTzKihNPC": return new SpiritTzKihNPC();
            case "SmokeDevilNPC": return new SmokeDevilNPC();
            case "RavenousLocustNPC": return new RavenousLocustNPC();
            case "SpiritScorpionNPC": return new SpiritScorpionNPC();
            case "GiantChinchompaNPC": return new GiantChinchompaNPC();
            case "ForgeRegentNPC": return new ForgeRegentNPC();
            case "SpiritSpiderNPC": return new SpiritSpiderNPC();
            case "MacawNPC": return new MacawNPC();
            case "FruitBatNPC": return new FruitBatNPC();
            case "SpiritCobraNPC": return new SpiritCobraNPC();
            case "PackYakNPC": return new PackYakNPC();
            case "BunyipNPC": return new BunyipNPC();
            case "PyreLordNPC": return new PyreLordNPC();
            case "AbyssalTitanNPC": return new AbyssalTitanNPC();
            case "SpiritGraahkNPC": return new SpiritGraahkNPC();
            case "BeaverNPC": return new BeaverNPC();
            case "CompostMoundNPC": return new CompostMoundNPC();
            case "HydraNPC": return new HydraNPC();
            case "VoidRavagerNPC": return voids.new VoidRavagerNPC();
            case "VoidShifterNPC": return voids.new VoidShifterNPC();
            case "VoidSpinnerNPC": return voids.new VoidSpinnerNPC();
            case "VoidTorcherNPC": return voids.new VoidTorcherNPC();
            case "SpiritCockatrice": return cockatrices.new SpiritCockatrice();
            case "SpiritGuthatrice": return cockatrices.new SpiritGuthatrice();
            case "SpiritZamatrice": return cockatrices.new SpiritZamatrice();
            case "SpiritPengatrice": return cockatrices.new SpiritPengatrice();
            case "SpiritCoraxatrice": return cockatrices.new SpiritCoraxatrice();
            case "SpiritVulatrice": return cockatrices.new SpiritVulatrice();
            case "SpiritSaratrice": return cockatrices.new SpiritSaratrice();
            default: throw new IllegalArgumentException(name);
        }
    }

    private static Node target(JSONObject state) {
        Object kind = state.get("target");
        if (kind == null) return null;
        Node node;
        switch ((String) kind) {
            case "npc": node = new NPC(((Number) state.get("targetId")).intValue(), W.location("t")); break;
            case "player": node = new Player(); break;
            case "scenery": node = new core.game.node.scenery.Scenery(((Number) state.get("targetId")).intValue(), (String) state.get("sceneryName"), W.location("t")); break;
            default: node = new Node() {}; break;
        }
        node.key = "t";
        if (!(node instanceof NPC)) setLocation(node, W.location("t"));
        return node;
    }

    private static void setLocation(Node node, core.game.world.map.Location l) {
        try {
            java.lang.reflect.Field f = Node.class.getDeclaredField("location");
            f.setAccessible(true);
            f.set(node, l);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Exception {
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        W.pulses.clear();
        W.nodes.clear();
        W.trace = new JSONArray();
        Player owner = new Player();
        owner.key = "p";
        setLocation(owner, W.location("p"));
        W.nodes.put("p", owner);
        for (String extra : new String[] {"a", "b"}) {
            NPC npc = new NPC(1, W.location("f"));
            npc.key = extra;
            W.nodes.put(extra, npc);
        }
        java.lang.reflect.Field shuffle = java.util.Collections.class.getDeclaredField("r");
        shuffle.setAccessible(true);
        shuffle.set(null, new java.util.Random(W.number("shuffleSeed", 0)));
        if (W.state.get("fruitBat") != null) owner.attributes.put("fruit-bat", W.number("fruitBat", 0));
        if (W.flag("cutscene")) owner.attributes.put("in-cutscene", new CutscenePlugin());
        if (W.flag("wolfDial")) owner.attributes.put("wolf-dial", new DialoguePlugin());
        Familiar familiar = null;
        Node target = null;
        Pulse last = null;
        DialoguePlugin dialogue = null;
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            Object value = null;
            String error = null;
            try {
                switch ((String) op.get("op")) {
                    case "construct": {
                        Familiar proto = prototype((String) c.get("class"));
                        familiar = proto.construct(owner, ((Number) c.get("id")).intValue());
                        JSONArray boosts = new JSONArray();
                        for (SkillBonus b : familiar.getBoosts()) boosts.add(W.list(b.getSkillId(), W.bits(b.getBonus())));
                        JSONArray ids = new JSONArray();
                        for (int id : familiar.getIds()) ids.add(id);
                        value = W.list(ids, familiar.text(), familiar.isPoisonImmune(), familiar.getCombatStyle().name(), boosts);
                        target = target(W.state);
                        W.nodes.put("f", familiar);
                        if (target != null) W.nodes.put("t", target);
                        break;
                    }
                    case "special":
                        value = familiar.special(new FamiliarSpecial(target));
                        break;
                    case "itemspecial": {
                        // The 662 packet on an inventory item: the item is the node and the item.
                        JSONArray a = (JSONArray) op.get("item");
                        core.game.node.item.Item item = new core.game.node.item.Item(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue());
                        item.setSlot(((Number) a.get(2)).intValue());
                        item.key = "i";
                        value = familiar.special(new FamiliarSpecial(item, 662, 0, item));
                        break;
                    }
                    case "configure":
                        core.game.interaction.UseWithHandler.last = null;
                        core.game.interaction.OptionHandler.last = null;
                        familiar.configure();
                        break;
                    case "usewith": {
                        // The configured use-with handler: the item (with its slot) used on the familiar.
                        JSONArray a = (JSONArray) op.get("item");
                        core.game.node.item.Item item = new core.game.node.item.Item(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue());
                        item.setSlot(((Number) a.get(2)).intValue());
                        item.key = "i";
                        Player user = owner;
                        if ("q".equals(op.get("player"))) {
                            user = new Player();
                            user.key = "q";
                            setLocation(user, W.location("q"));
                        }
                        value = core.game.interaction.UseWithHandler.last.handle(new core.game.interaction.NodeUsageEvent(user, item, familiar));
                        break;
                    }
                    case "option": {
                        // The configured option handler: a player (the owner or another) clicks the option on the familiar.
                        Player clicker = owner;
                        if ("q".equals(op.get("player"))) {
                            clicker = new Player();
                            clicker.key = "q";
                            setLocation(clicker, W.location("q"));
                        }
                        value = core.game.interaction.OptionHandler.last.handle(clicker, familiar, (String) op.get("option"));
                        break;
                    }
                    case "ticks":
                        W.state.put("ticks", op.get("ticks"));
                        break;
                    case "npctick":
                        familiar.tick();
                        break;
                    case "passive":
                        ((Forager) familiar).handlePassiveAction();
                        break;
                    case "produce":
                        value = ((Forager) familiar).produceItem();
                        break;
                    case "random":
                        value = ((Forager) familiar).getRandom();
                        break;
                    case "text":
                        value = familiar.text();
                        break;
                    case "charged":
                        value = familiar.isCharged();
                        break;
                    case "allowed":
                        value = ((BurdenBeast) familiar).isAllowed(owner, new core.game.node.item.Item(((Number) op.get("item")).intValue(), 1));
                        break;
                    case "visualize":
                        familiar.visualizeSpecialMove();
                        break;
                    case "pulse": {
                        last = W.pulses.remove(0);
                        value = last.pulse();
                        break;
                    }
                    case "again":
                        value = last.pulse();
                        break;
                    case "adjust":
                        familiar.adjustPlayerBattle(core.game.node.entity.combat.BattleState.declared());
                        break;
                    case "tick":
                        familiar.familiarTick();
                        break;
                    case "follow":
                        familiar.startFollowing();
                        break;
                    case "bucket": {
                        CompostMoundNPC mound = (CompostMoundNPC) familiar;
                        Node with = "t".equals(op.get("with")) ? target : familiar;
                        core.game.node.item.Item bucket = new core.game.node.item.Item(1925, 1, ((Number) op.get("slot")).intValue());
                        value = mound.new CompostBucketPlugin().handle(new core.game.interaction.NodeUsageEvent(owner, bucket, with));
                        break;
                    }
                    case "dopen":
                        dialogue = ((CompostMoundNPC) familiar).new CompostMoundDialogue(owner);
                        value = W.list(dialogue.open(), dialogue.stage());
                        break;
                    case "dhandle":
                        value = W.list(dialogue.handle(0, ((Number) op.get("button")).intValue()), dialogue.stage());
                        break;
                    case "attack":
                        familiar.onAttack((core.game.node.entity.Entity) target);
                        break;
                    case "canswing":
                        // The familiar's own combat handler on the target.
                        value = familiar.getCombatHandler().canSwing(familiar, (core.game.node.entity.Entity) target).name();
                        break;
                    case "swing":
                        value = familiar.getCombatHandler().swing(familiar, (core.game.node.entity.Entity) target,
                            core.game.node.entity.combat.BattleState.swingState());
                        break;
                    default:
                        throw new IllegalArgumentException(String.valueOf(op.get("op")));
                }
            } catch (NullPointerException e) {
                error = "Null";
            } catch (ClassCastException e) {
                error = "Cast";
            } catch (IndexOutOfBoundsException e) {
                error = "Index";
            }
            result.put("value", value);
            result.put("error", error);
            result.put("trace", W.trace);
            results.add(result);
        }
        return results;
    }
}
