package oracle;

import content.global.activity.jobs.Job;
import content.global.activity.jobs.JobManager;
import content.global.activity.jobs.TaskListReadListener;
import content.global.activity.jobs.WorkForInteractionListener;
import content.global.activity.jobs.impl.BoneBuryingJobs;
import content.global.activity.jobs.impl.CombatJobs;
import content.global.activity.jobs.impl.ProductionJobs;
import core.game.event.BoneBuryEvent;
import core.game.event.EventHook;
import core.game.event.NPCKillEvent;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.Map;
import kotlin.jvm.functions.Function2;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Drives the unmodified jobs classes over the recording world, one JSON case per line.
 *
 * Operations: `login` (JobManager's login listener), `define` (both listeners' defineListeners), `workFor` (the
 * "work-for" handler on an NPC), `read` (the task list's "read"), `button` (DialogueInterpreter.handle over the open
 * file), `bury` and `kill` (a BoneBuryEvent or NPCKillEvent through the player's hooks), `save` and `parse`
 * (JobManager's PersistPlayer members), `generate` (getInstance(player).generate), `generateFresh` (a new
 * JobManager(player).generate), `message`, `turnIn`, `reward` and `limit` (getInstance(player)'s members), `assign`
 * (the stored manager's fields set), `set` (the player's state changed) and `state` (the stored manager, the archive,
 * the inventory and the saved job attributes).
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

    private static Player player;

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        JSONObject s = (JSONObject) c.get("state");
        W.trace = null;
        W.reset(s);
        player = new Player((JSONObject) s.get("player"));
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
        if (e instanceof ClassCastException) return "Cast";
        if (e instanceof IndexOutOfBoundsException) return "Index";
        return e.getClass().getName() + ": " + e.getMessage();
    }

    private static int i(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    private static Job job(JSONArray a) {
        String type = (String) a.get(0);
        int index = ((Number) a.get(1)).intValue();
        switch (type) {
            case "PRODUCTION": return ProductionJobs.values()[index];
            case "COMBAT": return CombatJobs.values()[index];
            default: return BoneBuryingJobs.values()[index];
        }
    }

    @SuppressWarnings("unchecked")
    private static JSONArray describe(Job job) {
        if (job == null) return null;
        JSONArray a = new JSONArray();
        a.add(job.getType().name());
        a.add(((Enum<?>) job).name());
        return a;
    }

    @SuppressWarnings("unchecked")
    private static int dispatch(Class<?> type, core.game.event.Event event) {
        List<EventHook<?>> list = W.hooks.get(type);
        if (list == null) return 0;
        for (EventHook<?> hook : list) ((EventHook<core.game.event.Event>) (EventHook<?>) hook).process(player, event);
        return list.size();
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        switch ((String) op.get("op")) {
            case "login":
                new JobManager().login(player);
                return null;
            case "define":
                new WorkForInteractionListener().defineListeners();
                new TaskListReadListener().defineListeners();
                return null;
            case "workFor": {
                Function2<Player, Node, Boolean> h = (Function2<Player, Node, Boolean>) W.handlers.get("NPC");
                if (h == null) return "none";
                return h.invoke(player, new NPC(i(op, "npc")));
            }
            case "read": {
                Function2<Player, Node, Boolean> h = (Function2<Player, Node, Boolean>) W.handlers.get("ITEM");
                if (h == null) return "none";
                return h.invoke(player, new Item(13464));
            }
            case "button":
                return W.handle(op.get("c") == null ? 228 : i(op, "c"), i(op, "b"));
            case "bury":
                return dispatch(BoneBuryEvent.class, new BoneBuryEvent(i(op, "bone")));
            case "kill":
                return dispatch(NPCKillEvent.class, new NPCKillEvent(new NPC(i(op, "npc"))));
            case "save":
                new JobManager().savePlayer(player, new JSONObject());
                return null;
            case "parse":
                new JobManager().parsePlayer(player, new JSONObject());
                return null;
            case "generate":
                JobManager.getInstance(player).generate(new NPC(i(op, "npc")));
                return null;
            case "generateFresh":
                new JobManager(player).generate(new NPC(i(op, "npc")));
                return null;
            case "message":
                return JobManager.getInstance(player).getAssignmentMessage();
            case "turnIn":
                JobManager.getInstance(player).turnInItems();
                return null;
            case "reward":
                JobManager.getInstance(player).rewardPlayer();
                return null;
            case "limit":
                return JobManager.getInstance(player).hasReachedJobLimit();
            case "assign": {
                Object stored = player.attributes.get("job-manager");
                if (!(stored instanceof JobManager)) return "none";
                JobManager m = (JobManager) stored;
                m.setJob(op.get("job") == null ? null : job((JSONArray) op.get("job")));
                m.setJobAmount(i(op, "amount"));
                m.setJobOriginalAmount(i(op, "original"));
                return null;
            }
            case "set":
                player.update((JSONObject) op.get("state"));
                return null;
            case "state": {
                JSONObject r = new JSONObject();
                Object stored = player.attributes.get("job-manager");
                if (stored instanceof JobManager) {
                    JobManager m = (JobManager) stored;
                    JSONObject manager = new JSONObject();
                    manager.put("job", describe(m.getJob()));
                    manager.put("amount", m.getJobAmount());
                    manager.put("original", m.getJobOriginalAmount());
                    r.put("manager", manager);
                } else r.put("manager", null);
                JSONObject store = new JSONObject();
                for (Object e : W.store.entrySet()) {
                    Map.Entry<Object, Object> v = (Map.Entry<Object, Object>) e;
                    store.put(v.getKey(), ((Number) v.getValue()).longValue());
                }
                r.put("store", store);
                JSONObject held = new JSONObject();
                for (Map.Entry<Integer, Integer> e : player.held.entrySet())
                    if (e.getValue() != 0) held.put(Integer.toString(e.getKey()), e.getValue());
                r.put("held", held);
                JSONObject attrs = new JSONObject();
                for (String key : new String[] {"jobs:id", "jobs:type", "jobs:amount", "jobs:original_amount"}) {
                    Object v = player.attributes.get(key);
                    if (v != null) attrs.put(key, v);
                }
                r.put("attrs", attrs);
                r.put("open", W.file == null ? null : W.file.getClass().getSimpleName() + "@" + W.file.getStage());
                return r;
            }
            default:
                throw new IllegalStateException("unknown op " + op.get("op"));
        }
    }
}
