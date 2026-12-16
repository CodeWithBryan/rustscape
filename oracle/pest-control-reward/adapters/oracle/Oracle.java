package oracle;

import content.minigame.pestcontrol.reward.PCIslandOptionPlugin;
import content.minigame.pestcontrol.reward.PCRewardInterface;
import content.minigame.pestcontrol.reward.PCRewardInterface.Reward;
import core.game.component.Component;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Drives the unmodified PCRewardInterface and PCIslandOptionPlugin over the recording world, one JSON case per line.
 *
 * Operations: `boot` (new PCIslandOptionPlugin().newInstance: its registrations, ClassScanner.definePlugin of the
 * interface and the interface's newInstance), `open` (PCRewardInterface.open), `button` (the interface's handle with
 * the button), `exchange` (the island plugin's handle with the option), `calc` (calculateExperience), `condition`
 * (getSkillCondition), `pack` (constructPack of a constant), `forButton`, `attr` (the player's "pc-reward" or
 * "pc-reward:option" set directly). Every result carries the points after the operation.
 */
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

    private static int num(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        W.reset((JSONObject) c.get("state"));
        Player player = new Player("p");
        PCRewardInterface iface = new PCRewardInterface();
        PCIslandOptionPlugin island = new PCIslandOptionPlugin();
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op, player, iface, island));
            } catch (RuntimeException e) {
                result.put("throws", e.getClass().getSimpleName());
            }
            result.put("trace", W.trace);
            result.put("points", W.pointsNow());
            results.add(result);
        }
        return results;
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op, Player player, PCRewardInterface iface, PCIslandOptionPlugin island) throws Throwable {
        switch ((String) op.get("op")) {
            case "boot":
                island.newInstance(null);
                return null;
            case "open":
                PCRewardInterface.open(player);
                return null;
            case "button":
                return iface.handle(player, new Component(267), 0, num(op, "button"), 0, -1);
            case "exchange":
                return island.handle(player, new Node("npc"), (String) op.get("option"));
            case "calc":
                return PCRewardInterface.calculateExperience(player, num(op, "skill"), num(op, "points"));
            case "condition":
                return PCRewardInterface.getSkillCondition(player, num(op, "skill"));
            case "pack": {
                JSONArray items = new JSONArray();
                for (Item i : Reward.valueOf((String) op.get("reward")).constructPack()) {
                    JSONArray row = new JSONArray();
                    row.add(i.getId());
                    row.add(i.getAmount());
                    items.add(row);
                }
                return items;
            }
            case "forButton": {
                Reward r = Reward.forButton(num(op, "button"));
                return r == null ? null : r.name();
            }
            case "attr":
                if (op.get("reward") != null) {
                    player.setAttribute("pc-reward", Reward.valueOf((String) op.get("reward")));
                } else {
                    player.setAttribute("pc-reward:option", num(op, "option"));
                }
                return null;
            default:
                throw new IllegalStateException("unknown op " + op.get("op"));
        }
    }
}
