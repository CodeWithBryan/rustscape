package oracle;

import content.data.Quests;
import content.global.handlers.iface.tabs.QuestTabUtils;
import content.region.misthalin.lumbridge.quest.cooksassistant.CooksAssistant;
import content.region.misthalin.lumbridge.quest.runemysteries.RuneMysteries;
import content.region.asgarnia.taverley.quest.WolfWhistle;
import content.region.asgarnia.taverley.quest.DruidicRitual;
import content.region.asgarnia.burthorpe.quest.deathplateau.DeathPlateau;
import content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer;
import core.game.content.quest.fremtrials.FremennikTrials;
import content.region.desert.alkharid.quest.princealirescue.PrinceAliRescue;
import content.region.kandarin.ardougne.quest.plaguecity.PlagueCity;
import content.region.desert.quest.deserttreasure.DesertTreasure;
import content.region.misthalin.digsite.quest.thedigsite.TheDigSite;
import content.region.misthalin.dorgeshuun.quest.thelosttribe.LostTribe;
import content.region.misthalin.quest.priestinperil.PriestInPeril;
import content.region.misthalin.lumbridge.quest.lostcity.LostCity;
import content.region.misthalin.varrock.quest.gertrude.GertrudesCat;
import content.region.fremennik.lighthouse.quest.horror.HorrorFromTheDeep;
import content.region.misthalin.lumbridge.quest.sheepshearer.SheepShearer;
import content.region.asgarnia.rimmington.quest.witchpotion.WitchsPotion;
import content.region.kandarin.quest.tree.TreeGnomeVillage;
import content.region.kandarin.ardougne.quest.clocktower.ClockTower;
import content.region.kandarin.ardougne.quest.monksfriend.MonksFriend;
import content.region.kandarin.quest.waterfall.WaterfallQuest;
import content.region.misthalin.draynor.quest.vampire.VampireSlayer;
import content.region.asgarnia.taverley.quest.witchshouse.WitchsHouse;
import content.region.kandarin.quest.scorpioncatcher.ScorpionCatcher;
import content.region.karamja.quest.junglepotion.JunglePotion;
import content.region.kandarin.seers.quest.merlinsquest.MerlinCrystal;
import content.region.kandarin.ardougne.quest.hazeelcult.HazeelCult;
import content.region.kandarin.ardougne.quest.arena.FightArena;
import content.region.kandarin.ardougne.quest.sheepherder.SheepHerder;
import content.region.asgarnia.portsarim.quest.piratestreasure.PiratesTreasure;
import content.region.misthalin.lumbridge.quest.therestlessghost.RestlessGhost;
import content.region.misthalin.draynor.quest.ernest.ErnestTheChicken;
import content.region.asgarnia.falador.quest.blackknightsfortress.BlackKnightsFortress;
import content.region.asgarnia.falador.quest.TheKnightsSword;
import content.region.misthalin.varrock.quest.romeo.RomeoJuliet;
import content.region.misthalin.varrock.quest.shieldofarrav.ShieldofArrav;
import content.region.asgarnia.burthorpe.quest.heroesquest.HeroesQuest;
import content.region.asgarnia.burthorpe.quest.trollstronghold.TrollStronghold;
import content.region.misthalin.varrock.quest.familycrest.FamilyCrest;
import content.region.morytania.quest.naturespirit.NatureSpiritQuest;
import content.region.morytania.quest.creatureoffenkenstrain.CreatureOfFenkenstrain;
import content.region.morytania.quest.hauntedmine.HauntedMine;
import content.region.misthalin.lumbridge.quest.tearsofguthix.TearsOfGuthix;
import content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GoblinDiplomacy;
import content.region.asgarnia.falador.quest.doricsquest.DoricsQuest;
import content.region.misthalin.wiztower.quest.ImpCatcher;
import content.region.misthalin.varrock.quest.demonslayer.DemonSlayer;
import core.api.ContentAPIKt;
import core.game.component.Component;
import core.game.node.entity.player.Player;
import core.game.node.entity.player.link.quest.Quest;
import core.game.node.entity.player.link.quest.QuestRepository;
import core.game.requirement.*;
import core.game.system.command.CommandMapping;
import core.game.system.command.sets.QuestCommandSet;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.util.*;
import kotlin.Pair;
import org.json.simple.JSONValue;
import org.json.simple.parser.JSONParser;

/** Reads one case per line, runs its operations against the unchanged quest framework and prints what it did. */
public class Support {
    static Map input;
    static List<Object> events;
    static int calls, failAt;
    static boolean quiet;
    static Player player;
    static Map<String, Player> players;
    static Map<String, Quest> objects;
    static Component opened;
    static long seeds;
    static kotlin.jvm.functions.Function1<Integer, Boolean> queued;

    public static class Failure extends RuntimeException {}

    static int n(Object o) { return ((Number) o).intValue(); }

    public static void emit(String name, Object... args) {
        if (quiet) return;
        List row = new ArrayList();
        row.add(name);
        for (Object a : args) row.add(a);
        events.add(row);
        calls++;
        if (calls == failAt) throw new Failure();
    }

    static Map spec(Player p) {
        for (Object o : (List) input.get("players")) {
            Map m = (Map) o;
            if (m.get("name").equals(p.getName())) return m;
        }
        throw new IllegalStateException("no player " + p.getName());
    }
    static Map acting() { return spec(player); }

    public static Object attribute(String key, Object fail) {
        Map a = (Map) acting().get("attributes");
        return a != null && a.containsKey(key) ? a.get(key) : fail;
    }
    public static int amount(int id) {
        Map i = (Map) acting().get("inventory");
        Object v = i == null ? null : i.get(String.valueOf(id));
        return v == null ? 0 : n(v);
    }
    public static int held(String container, int id) {
        Map i = (Map) acting().get(container);
        Object v = i == null ? null : i.get(String.valueOf(id));
        return v == null ? 0 : n(v);
    }
    public static boolean dsAttribute(String key) {
        List a = (List) acting().get("dsAttributes");
        return a != null && a.contains(key);
    }
    public static int level(int skill) {
        Map l = (Map) acting().get("levels");
        Object v = l == null ? null : l.get(String.valueOf(skill));
        return v == null ? 1 : n(v);
    }
    public static int dynamic(int skill) {
        Map l = (Map) acting().get("dynamic");
        Object v = l == null ? null : l.get(String.valueOf(skill));
        return v == null ? 1 : n(v);
    }
    public static int varbit(int id) {
        Map l = (Map) acting().get("varbits");
        Object v = l == null ? null : l.get(String.valueOf(id));
        return v == null ? 0 : n(v);
    }
    public static int varp(int id) {
        Map l = (Map) acting().get("varps");
        Object v = l == null ? null : l.get(String.valueOf(id));
        return v == null ? 0 : n(v);
    }
    /** RandomFunction.RANDOM.nextInt's answer: the case's "draw" (default 0). */
    public static int draw() {
        Object v = acting().get("draw");
        return v == null ? 0 : n(v);
    }
    /** FamiliarManager.hasFamiliar's answer: the case's "familiar" (default false). */
    /** RegionManager.getObject's answer: the case's "scenery" id, else null. */
    public static Integer scenery() {
        Object v = acting().get("scenery");
        return v == null ? null : n(v);
    }
    public static boolean familiar() { return Boolean.TRUE.equals(acting().get("familiar")); }
    /** Properties.getCombatLevel's answer: the case's "combat" (default 3). */
    public static int combat() {
        Object v = acting().get("combat");
        return v == null ? 3 : ((Number) v).intValue();
    }
    public static boolean room() {
        Object v = acting().get("room");
        return v == null || Boolean.TRUE.equals(v);
    }
    public static Player online(String name) {
        List names = (List) input.get("online");
        return names != null && names.contains(name) ? players.get(name) : null;
    }
    public static void opened(Component c) { opened = c; }
    /** The acting player's location: the case's "location" [x, y, z], else Lumbridge's (3222, 3218, 0). */
    public static core.game.world.map.Location location() {
        List l = (List) acting().get("location");
        return l == null ? new core.game.world.map.Location(3222, 3218, 0) : new core.game.world.map.Location(n(l.get(0)), n(l.get(1)), n(l.get(2)));
    }
    /** The last script queueScript queued, for run_queued. */
    public static void queued(kotlin.jvm.functions.Function1<Integer, Boolean> script) { queued = script; }
    /** The seed of a `new Random()` in Quest.class (redirected by Rewrite.java): 1, 2, ... per case, recorded. */
    // TearsOfGuthix.daysLeft's System.currentTimeMillis(), redirected in the compiled class file (Rewrite.java):
    // recorded and answered from the acting player's "now" (a fixed instant when unset).
    public static long currentTimeMillis() {
        emit("current_time_millis");
        Object v = acting().get("now");
        return v == null ? 1700000000000L : ((Number) v).longValue();
    }
    // Skills.getTotalXp (TearsOfGuthix's xpLeft): recorded and answered from the acting player's "totalXp".
    public static int totalXp() {
        Object v = acting().get("totalXp");
        return v == null ? 0 : n(v);
    }

    public static long nextSeed() {
        long seed = ++seeds;
        emit("new_random", seed);
        return seed;
    }

    public static String error(Throwable t) {
        if (t instanceof Failure) return "Binding";
        if (t instanceof NullPointerException) return "Null";
        if (t instanceof IndexOutOfBoundsException) return "Index: " + t.getMessage();
        if (t instanceof IllegalStateException) return "IllegalState: " + t.getMessage();
        if (t instanceof ClassCastException) return "Cast";
        return "Unexpected " + t.getClass().getName() + ": " + t.getMessage();
    }

    @SuppressWarnings("unchecked")
    static Map<Quests, Quest> registry() { return QuestRepository.getQuests(); }

    static Field field(Class<?> c, String name) throws Exception {
        Field f = c.getDeclaredField(name);
        f.setAccessible(true);
        return f;
    }

    static Quest build(Map q) {
        String kind = (String) q.get("kind");
        if ("cooks".equals(kind)) return new CooksAssistant();
        if ("rune".equals(kind)) return new RuneMysteries();
        if ("wolf".equals(kind)) return new WolfWhistle();
        if ("druidic".equals(kind)) return new DruidicRitual();
        if ("deathplateau".equals(kind)) return new DeathPlateau();
        if ("dragon".equals(kind)) return new DragonSlayer();
        if ("fremennik".equals(kind)) return new FremennikTrials();
        if ("prince".equals(kind)) return new PrinceAliRescue();
        if ("priest".equals(kind)) return new PriestInPeril();
        if ("lost".equals(kind)) return new LostCity();
        if ("gertrude".equals(kind)) return new GertrudesCat();
        if ("horror".equals(kind)) return new HorrorFromTheDeep();
        if ("sheep".equals(kind)) return new SheepShearer();
        if ("witch".equals(kind)) return new WitchsPotion();
        if ("tree".equals(kind)) return new TreeGnomeVillage();
        if ("clock".equals(kind)) return new ClockTower();
        if ("monks".equals(kind)) return new MonksFriend();
        if ("waterfall".equals(kind)) return new WaterfallQuest();
        if ("doric".equals(kind)) return new DoricsQuest();
        if ("vampire".equals(kind)) return new VampireSlayer();
        if ("pirate".equals(kind)) return new PiratesTreasure();
        if ("ghost".equals(kind)) return new RestlessGhost();
        if ("ernest".equals(kind)) return new ErnestTheChicken();
        if ("bkf".equals(kind)) return new BlackKnightsFortress();
        if ("sword".equals(kind)) return new TheKnightsSword();
        if ("romeo".equals(kind)) return new RomeoJuliet();
        if ("arrav".equals(kind)) return new ShieldofArrav();
        if ("heroes".equals(kind)) return new HeroesQuest();
        if ("troll".equals(kind)) return new TrollStronghold();
        if ("crest".equals(kind)) return new FamilyCrest();
        if ("nature".equals(kind)) return new NatureSpiritQuest();
        if ("fenk".equals(kind)) return new CreatureOfFenkenstrain();
        if ("haunted".equals(kind)) return new HauntedMine();
        if ("tears".equals(kind)) return new TearsOfGuthix();
        if ("goblin".equals(kind)) return new GoblinDiplomacy();
        if ("witchhouse".equals(kind)) return new WitchsHouse();
        if ("scorpion".equals(kind)) return new ScorpionCatcher();
        if ("jungle".equals(kind)) return new JunglePotion();
        if ("merlin".equals(kind)) return new MerlinCrystal();
        if ("hazeel".equals(kind)) return new HazeelCult();
        if ("arena".equals(kind)) return new FightArena();
        if ("herder".equals(kind)) return new SheepHerder();
        if ("plague".equals(kind)) return new PlagueCity();
        if ("desert".equals(kind)) return new DesertTreasure();
        if ("digsite".equals(kind)) return new TheDigSite();
        if ("tribe".equals(kind)) return new LostTribe();
        if ("imp".equals(kind)) return new ImpCatcher();
        if ("demon".equals(kind)) return new DemonSlayer();
        List configs = (List) q.get("configs");
        int[] values = new int[configs.size()];
        for (int i = 0; i < values.length; i++) values[i] = n(configs.get(i));
        Map overrides = (Map) q.getOrDefault("overrides", new HashMap());
        return new CaseQuest(Quests.valueOf((String) q.get("quest")), n(q.get("index")), n(q.get("button")), n(q.get("points")), values, overrides);
    }

    static Player makePlayer(Map spec) throws Exception {
        Player p = new Player((String) spec.get("name"));
        p.questRepository = new QuestRepository(p);
        Map<Integer, Integer> stages = p.questRepository.getQuestList();
        for (Object o : (List) spec.getOrDefault("stages", new ArrayList())) {
            List s = (List) o;
            stages.put(n(s.get(0)), n(s.get(1)));
        }
        field(QuestRepository.class, "points").setInt(p.questRepository, n(spec.getOrDefault("points", 0L)));
        return p;
    }

    static void setup(Map c) throws Exception {
        registry().clear();
        objects = new HashMap<>();
        opened = null;
        queued = null;
        seeds = 0;
        List quests = (List) c.get("quests");
        List late = new ArrayList();
        for (Object o : quests) {
            Map q = (Map) o;
            Quest quest = build(q);
            objects.put(quest.getQuest().name(), quest);
            String when = (String) q.getOrDefault("when", "before");
            if ("before".equals(when)) QuestRepository.register(quest);
            else if ("scan".equals(when)) ScanKt.scanQuest(quest);
            else if ("after".equals(when)) late.add(quest);
        }
        players = new LinkedHashMap<>();
        for (Object o : (List) c.get("players")) {
            Player p = makePlayer((Map) o);
            players.put(p.getName(), p);
        }
        player = players.values().iterator().next();
        for (Object o : late) QuestRepository.register((Quest) o);
    }

    static Quest quest(Map op) {
        String name = (String) op.get("quest");
        Quest q = objects.get(name);
        if (q == null) throw new IllegalStateException("case names no quest " + name);
        return q;
    }
    static Quests constant(Map op) { return Quests.valueOf((String) op.get("quest")); }
    static Object label(Quest q) { return q == null ? null : q.getQuest().name(); }

    static Object req(Requirement r) {
        if (r instanceof QPCumulative) return Arrays.asList("qpc", ((QPCumulative) r).getAmount());
        if (r instanceof QPReq) return Arrays.asList("qp", ((QPReq) r).getAmount());
        if (r instanceof SkillReq) { SkillReq s = (SkillReq) r; return Arrays.asList("skill", s.getSkillId(), s.getLevel(), s.getSoft()); }
        if (r instanceof QuestReq) { QuestReq q = (QuestReq) r; return Arrays.asList("quest", q.getQuestReq().name(), q.getStageRequired()); }
        throw new IllegalStateException("requirement " + r);
    }
    static Requirement unreq(Object o) {
        List l = (List) o;
        switch ((String) l.get(0)) {
            case "skill": return new SkillReq(n(l.get(1)), n(l.get(2)), Boolean.TRUE.equals(l.get(3)));
            case "quest": return new QuestReq(QuestRequirements.valueOf((String) l.get(1)), n(l.get(2)));
            case "qp": return new QPReq(n(l.get(1)));
            case "qpc": return new QPCumulative(n(l.get(1)));
        }
        throw new IllegalStateException("requirement " + l);
    }
    static Object pair(Pair<Boolean, List<Requirement>> p) {
        List reqs = new ArrayList();
        for (Requirement r : p.getSecond()) reqs.add(req(r));
        return Arrays.asList(p.getFirst(), reqs);
    }
    static List ints(int[] a) {
        List l = new ArrayList();
        for (int v : a) l.add(v);
        return l;
    }
    static String[] args(Map op) {
        List l = (List) op.get("args");
        String[] out = new String[l.size()];
        for (int i = 0; i < out.length; i++) out[i] = (String) l.get(i);
        return out;
    }

    static Object run(Map op) throws Throwable {
        String name = (String) op.get("op");
        QuestRepository repo = player.getQuestRepository();
        switch (name) {
            // Quest members
            case "start": quest(op).start(player); return null;
            case "draw_journal": quest(op).drawJournal(player, n(op.get("stage"))); return null;
            case "finish": quest(op).finish(player); return null;
            case "line": quest(op).line(player, (String) op.get("message"), n(op.get("line"))); return null;
            case "line_crossed": quest(op).line(player, (String) op.get("message"), n(op.get("line")), Boolean.TRUE.equals(op.get("crossed"))); return null;
            case "limit_scrolling": quest(op).limitScrolling(player, n(op.get("line")), Boolean.TRUE.equals(op.get("top"))); return null;
            case "draw_reward": quest(op).drawReward(player, (String) op.get("text"), n(op.get("line"))); return null;
            case "set_stage": quest(op).setStage(player, n(op.get("stage"))); return null;
            case "reset": quest(op).reset(player); return null;
            case "get_config": return ints(quest(op).getConfig(player, n(op.get("stage"))));
            case "is_started": return quest(op).isStarted(player);
            case "is_completed": return quest(op).isCompleted(player);
            case "get_stage": return quest(op).getStage(player);
            case "has_requirements": return quest(op).hasRequirements(player);
            case "to_string": return quest(op).toString();
            case "close_reward": return opened.getCloseEvent().close(player, opened);
            case "run_queued": return queued.invoke(n(op.get("stage")));
            case "login": ((core.api.LoginListener) quest(op)).login(player); return null;
            case "scan": ScanKt.scanQuest(quest(op)); return null;
            // QuestRepository
            case "sync_tab": repo.syncronizeTab(player); return null;
            case "repo_set_stage": repo.setStage(quest(op), n(op.get("stage"))); return null;
            case "repo_set_stage_nonmonotonic": repo.setStageNonmonotonic(quest(op), n(op.get("stage"))); return null;
            case "increment_points": repo.incrementPoints(n(op.get("value"))); return null;
            case "dock_points": repo.dockPoints(n(op.get("value"))); return null;
            case "sync_points": repo.syncPoints(); return null;
            case "available_points": return repo.getAvailablePoints();
            case "for_button": return label(repo.forButtonId(n(op.get("button"))));
            case "for_index": return label(repo.forIndex(n(op.get("index"))));
            case "has_completed_all": return repo.hasCompletedAll();
            case "is_complete": return repo.isComplete(constant(op));
            case "has_started": return repo.hasStarted(constant(op));
            case "stage_of": return repo.getStage(constant(op));
            case "repo_get_stage": return repo.getStage(quest(op));
            case "get_quest": return label(repo.getQuest(constant(op)));
            case "points": return repo.getPoints();
            // Requirements
            case "evaluate": return pair(unreq(op.get("req")).evaluate(player));
            // ContentAPI
            case "api_points": return ContentAPIKt.getQuestPoints(player);
            case "api_stage": return ContentAPIKt.getQuestStage(player, constant(op));
            case "api_set_stage": ContentAPIKt.setQuestStage(player, constant(op), n(op.get("stage"))); return null;
            case "api_in_progress": return ContentAPIKt.isQuestInProgress(player, constant(op), n(op.get("start")), n(op.get("end")));
            case "api_started": return ContentAPIKt.isQuestStarted(player, constant(op));
            case "api_complete": return ContentAPIKt.isQuestComplete(player, constant(op));
            case "api_get_quest": return label(ContentAPIKt.getQuest(player, constant(op)));
            case "api_start": return ContentAPIKt.startQuest(player, constant(op));
            case "api_finish": ContentAPIKt.finishQuest(player, constant(op)); return null;
            case "api_has_req": return ContentAPIKt.hasRequirement(player, constant(op), Boolean.TRUE.equals(op.get("message")));
            case "api_has_quest_req": return ContentAPIKt.hasRequirement(player, (QuestReq) unreq(op.get("req")), Boolean.TRUE.equals(op.get("message")));
            case "api_require": return ContentAPIKt.requireQuest(player, constant(op), (String) op.get("message"));
            // QuestTabUtils
            case "show_requirements": QuestTabUtils.showRequirementsInterface(player, n(op.get("button"))); return null;
            // QuestCommandSet
            case "command": CommandMapping.commands.get(n(op.get("lambda")) - 1).getHandle().invoke(player, args(op)); return null;
        }
        throw new IllegalStateException("unknown op " + name);
    }

    static Map snapshot() {
        Map state = new LinkedHashMap();
        List names = new ArrayList();
        for (Quests q : registry().keySet()) names.add(q.name());
        state.put("registry", names);
        List ps = new ArrayList();
        for (Player p : players.values()) {
            Map m = new LinkedHashMap();
            m.put("name", p.getName());
            m.put("points", p.getQuestRepository().getPoints());
            List stages = new ArrayList();
            for (Map.Entry<Integer, Integer> e : p.getQuestRepository().getQuestList().entrySet()) stages.add(Arrays.asList(e.getKey(), e.getValue()));
            m.put("stages", stages);
            ps.add(m);
        }
        state.put("players", ps);
        state.put("opened", opened == null ? null : Arrays.asList(opened.getId(), opened.getCloseEvent() != null));
        return state;
    }

    /** The original's tables, for the native port's: Quests, QuestRequirements and getNameForButton. */
    static Map tables() throws Exception {
        Map out = new LinkedHashMap();
        List quests = new ArrayList();
        for (Quests q : Quests.values()) quests.add(Arrays.asList(q.name(), q.getQuestName(), q.toString()));
        out.put("quests", quests);
        List reqs = new ArrayList();
        for (QuestRequirements r : QuestRequirements.values()) {
            List inner = new ArrayList();
            for (Requirement x : r.getRequirements()) inner.add(req(x));
            reqs.add(Arrays.asList(r.name(), r.getQuest().name(), inner));
        }
        out.put("requirements", reqs);
        Method name = QuestTabUtils.class.getDeclaredMethod("getNameForButton", int.class);
        name.setAccessible(true);
        List buttons = new ArrayList();
        for (int b = -1; b <= 170; b++) buttons.add(Arrays.asList(b, name.invoke(QuestTabUtils.INSTANCE, b)));
        out.put("buttons", buttons);
        return out;
    }

    public static void main(String[] args) throws Exception {
        if (args.length > 0 && args[0].equals("--tables")) {
            System.out.write(JSONValue.toJSONString(tables()).getBytes(StandardCharsets.UTF_8));
            System.out.flush();
            return;
        }
        // Standard output (HeroesQuest.reset's println) is not modelled: it is discarded while the cases run, and the
        // rows are written to the real stream.
        java.io.PrintStream stdout = System.out;
        System.setOut(new java.io.PrintStream(java.io.OutputStream.nullOutputStream()));
        new QuestCommandSet().newInstance(null);
        events = new ArrayList<>();
        BufferedReader reader = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        JSONParser parser = new JSONParser();
        String line;
        StringBuilder out = new StringBuilder();
        while ((line = reader.readLine()) != null) {
            if (line.isEmpty()) continue;
            input = (Map) parser.parse(line);
            Map original = (Map) parser.parse(line);
            events = new ArrayList<>();
            quiet = true;
            setup(input);
            quiet = false;
            List results = new ArrayList();
            Map previous = snapshot();
            Map initial = previous;
            for (Object o : (List) input.get("ops")) {
                Map op = (Map) o;
                events = new ArrayList<>();
                calls = 0;
                failAt = op.containsKey("failAt") ? n(op.get("failAt")) : -1;
                Map step = new LinkedHashMap();
                Object result = null;
                String error = null;
                try {
                    result = run(op);
                } catch (Throwable t) {
                    error = error(t);
                }
                step.put("result", result);
                step.put("error", error);
                step.put("events", events);
                Map state = snapshot();
                step.put("state", state.equals(previous) ? null : state);
                previous = state;
                results.add(step);
            }
            Map row = new LinkedHashMap();
            row.put("input", original);
            row.put("expected", results);
            row.put("initial", initial);
            out.append(JSONValue.toJSONString(row)).append('\n');
        }
        stdout.write(out.toString().getBytes(StandardCharsets.UTF_8));
        stdout.flush();
    }
}
