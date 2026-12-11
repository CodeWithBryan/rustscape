package oracle;

import content.global.skill.magic.SpellListeners;
import content.global.skill.magic.modern.ModernListeners;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unchanged spell listener sources over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();
    public static Player player() { return PLAYER; }

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        new ModernListeners().defineListeners();
        new content.global.skill.magic.lunar.LunarListeners().defineListeners();
        // MTAListeners.kt's spell listener: the playground's alchemy on the arena's five items.
        new content.minigame.mta.MTASpellListeners().defineListeners();
        // The standard book's MagicSpell plugins register themselves (each class's newInstance), and
        // BoltEnchantingInterface its component (ComponentDefinition.put).
        new content.minigame.mta.EnchantSpell().newInstance(null);
        new content.global.skill.magic.modern.EnchantCrossbowSpell().newInstance(null);
        new content.global.skill.magic.modern.ChargeSpell().newInstance(null);
        new content.minigame.mta.TelekineticGrabSpell().newInstance(null);
        new content.minigame.bountyhunter.BountyLocateSpell().newInstance(null);
        // The ancient book's teleports (AncientTeleportPlugin.newInstance).
        new content.global.skill.magic.ancient.AncientTeleportPlugin().newInstance(null);
        // The standard book's teleother spells (TeleotherSpells.newInstance).
        new content.global.skill.magic.modern.TeleotherSpells().newInstance(null);
        new content.global.handlers.iface.BoltEnchantingInterface().newInstance(null);
        // The lunar book's MagicSpell plugins (their newInstance).
        new content.global.skill.magic.lunar.MagicImbueSpell().newInstance(null);
        new content.global.skill.magic.lunar.VengeanceSpell().newInstance(null);
        new content.global.skill.magic.lunar.HealSpell().newInstance(null);
        new content.global.skill.magic.lunar.StatBoostSpell().newInstance(null);
        new content.global.skill.magic.lunar.StatRestoreSpell().newInstance(null);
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
        W.movement = null;
        W.script = null;
        W.create = null;
        W.maxAmount = null;
        W.pulse = null;
        W.timer = null;
        W.slots.clear();
        W.others.clear();
        W.lambdas.clear();
        W.dialogue = null;
        W.destination = null;
        Object free = W.state.get("free");
        content.minigame.mta.impl.AlchemistZone.freeConvert =
                free == null ? null : content.minigame.mta.impl.AlchemistZone.AlchemistItem.valueOf((String) free);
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
            result.put("inv", copy(W.state.get("inv")));
            result.put("attr", copy(W.state.get("attr")));
            results.add(result);
        }
        return results;
    }

    private static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof IndexOutOfBoundsException) return "Index";
        if (e instanceof ClassCastException) return "Cast";
        return e.getClass().getName();
    }

    /** The node a run names: none, an inventory slot's item, or a scenery at a tile. */
    private static Node node(Object spec) {
        if (spec == null) return null;
        JSONObject n = (JSONObject) spec;
        switch ((String) n.get("kind")) {
            case "item": {
                int slot = ((Number) n.get("slot")).intValue();
                JSONArray s = W.slot(slot);
                return Item.inSlot(((Number) s.get(0)).intValue(), ((Number) s.get(1)).intValue(), slot);
            }
            case "scenery":
                return new Scenery(((Number) n.get("id")).intValue(), Location.of(n.get("at")));
            case "self":
                return PLAYER;
            case "ground":
                return new core.game.node.item.GroundItem(((Number) n.get("id")).intValue(), ((Number) n.get("amount")).intValue(),
                        ((Number) n.get("charge")).intValue(), Location.of(n.get("at")));
            case "npc":
                return new core.game.node.entity.npc.NPC(((Number) n.get("id")).intValue());
            case "player":
                return W.other(((Number) n.get("id")).intValue());
            default:
                throw new IllegalArgumentException((String) n.get("kind"));
        }
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) {
        String kind = (String) op.get("op");
        switch (kind) {
            case "listeners": {
                // Every registered key and its range, sorted.
                List<String> keys = new ArrayList<>();
                for (Map.Entry<String, Integer> e : SpellListeners.INSTANCE.getSpellRanges().entrySet()) keys.add(e.getKey() + "=" + e.getValue());
                Collections.sort(keys);
                JSONArray all = new JSONArray();
                all.addAll(keys);
                return all;
            }
            case "set":
                W.state.putAll((JSONObject) copy(op.get("state")));
                return null;
            case "altars":
                // MagicAltarListener.defineListeners: its one registration.
                new content.global.skill.magic.MagicAltarListener().defineListeners();
                return W.registration;
            case "kits":
                // HunterKitInteraction.defineListeners: its one registration.
                new content.global.skill.magic.lunar.HunterKitInteraction().defineListeners();
                return W.registration;
            case "tablets":
                // SpellTablets.defineListeners: its two registrations.
                W.registrations = new JSONArray();
                new content.global.skill.magic.SpellTablets().defineListeners();
                return W.registrations;
            case "tablet": {
                new content.global.skill.magic.SpellTablets().defineListeners();
                Node tablet = node(op.get("node"));
                return W.interactions.get(tablet.getId()).invoke(PLAYER, tablet);
            }
            case "kit":
                new content.global.skill.magic.lunar.HunterKitInteraction().defineListeners();
                return W.interaction.invoke(PLAYER, node(op.get("node")));
            case "contactListeners":
                // NPCContactInterface.defineInterfaceListeners: its three registrations.
                W.ifaceRegistrations = new JSONArray();
                new content.global.handlers.iface.NPCContactInterface().defineInterfaceListeners();
                return W.ifaceRegistrations;
            case "contactOpen":
                new content.global.handlers.iface.NPCContactInterface().defineInterfaceListeners();
                return W.ifaceOpen.invoke(PLAYER, new core.game.component.Component(429));
            case "contactClose":
                new content.global.handlers.iface.NPCContactInterface().defineInterfaceListeners();
                return W.ifaceClose.invoke(PLAYER, new core.game.component.Component(429));
            case "contactButton":
                new content.global.handlers.iface.NPCContactInterface().defineInterfaceListeners();
                return W.ifaceButton.invoke(PLAYER, new core.game.component.Component(429), 155,
                        ((Number) op.get("button")).intValue(), -1, -1);
            case "swapIds":
                return new JSONArray() {{ for (int id : new content.global.skill.magic.SpellbookSwapDialogue().getIds()) add(id); }};
            case "swapOpen": {
                // newInstance(player), then open(args): the interpreter's key alone, or the perk's two.
                W.dialogue = new content.global.skill.magic.SpellbookSwapDialogue().newInstance(PLAYER);
                Object[] args = ((Number) op.get("args")).intValue() > 1 ? new Object[] {3264731, true} : new Object[] {3264731};
                return W.dialogue.open(args);
            }
            case "swapHandle":
                return W.dialogue.handle(((Number) op.get("iface")).intValue(), ((Number) op.get("button")).intValue());
            case "mazeListeners":
                // MTAListeners.defineListeners: the maze guardian's talk-to and its destination.
                W.registrations = new JSONArray();
                new content.minigame.mta.MTAListeners().defineListeners();
                return W.registrations;
            case "mazeTalk": {
                new content.minigame.mta.MTAListeners().defineListeners();
                Node npc = node(op.get("node"));
                return W.interactions.get(npc.getId()).invoke(PLAYER, npc);
            }
            case "mazeDest":
                new content.minigame.mta.MTAListeners().defineListeners();
                return W.destination.invoke(PLAYER, node(op.get("node"))).json();
            case "altar":
                new content.global.skill.magic.MagicAltarListener().defineListeners();
                return W.interaction.invoke(PLAYER, node(op.get("node")));
            case "run":
                SpellListeners.run(((Number) op.get("button")).intValue(), ((Number) op.get("type")).intValue(), (String) op.get("book"), PLAYER, node(op.get("node")));
                return null;
            case "spells": {
                // Every registered MagicSpell plugin: book, button, class, level, experience, runes and delay.
                JSONArray all = new JSONArray();
                for (core.game.node.entity.player.link.SpellBookManager.SpellBook book : core.game.node.entity.player.link.SpellBookManager.SpellBook.values()) {
                    List<Integer> ids = new ArrayList<>(book.getSpells().keySet());
                    Collections.sort(ids);
                    for (int id : ids) {
                        core.game.node.entity.combat.spell.MagicSpell spell = book.getSpell(id);
                        JSONArray row = new JSONArray();
                        row.add(book.name()); row.add(id); row.add(spell.getClass().getSimpleName()); row.add(spell.getSpellId());
                        row.add(spell.levelRequirement()); row.add(W.bits(spell.getExperience())); row.add(spell.getDelay());
                        if (spell.getCastRunes() == null) row.add(null);
                        else { JSONArray runes = new JSONArray(); for (Item i : spell.getCastRunes()) runes.add(i.json()); row.add(runes); }
                        all.add(row);
                    }
                }
                return all;
            }
            case "cast":
                return core.game.node.entity.combat.spell.MagicSpell.castSpell(PLAYER,
                        core.game.node.entity.player.link.SpellBookManager.SpellBook.valueOf((String) op.get("book")),
                        ((Number) op.get("spell")).intValue(), node(op.get("node")));
            case "pulse":
                return W.pulse.pulse();
            case "bolt":
                return W.component.handle(PLAYER, new core.game.component.Component(432), 0, ((Number) op.get("button")).intValue(), -1, -1);
            case "timer":
                return W.timer.run(PLAYER);
            case "update":
                return W.movement.update();
            case "contact":
                // NPCContactInterface's call of the stored "contact-caller" lambda.
                ((kotlin.jvm.functions.Function0<?>) W.lambdas.get("contact-caller")).invoke();
                return null;
            case "script":
                return W.script.invoke(((Number) op.get("stage")).intValue());
            case "maxAmount":
                return W.maxAmount.invoke(((Number) op.get("item")).intValue());
            case "create":
                W.create.invoke(((Number) op.get("item")).intValue(), ((Number) op.get("amount")).intValue());
                return null;
            default:
                throw new IllegalArgumentException(kind);
        }
    }

    /** A deep copy through the JSON text, so a case never shares state. */
    private static Object copy(Object value) {
        try {
            return new JSONParser().parse(JSONObject.toJSONString(Collections.singletonMap("v", value)).replaceFirst("^\\{\"v\":", "").replaceFirst("\\}$", ""));
        } catch (org.json.simple.parser.ParseException e) {
            throw new IllegalStateException(e);
        }
    }
}
