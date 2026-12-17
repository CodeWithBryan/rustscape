package core.game.bots;

import core.game.world.map.Location;
import oracle.W;

/** Adapter: the Pest Control test bots are recorded (true: novice). */
public final class PvMBotsBuilder {
    public static void createPestControlTestBot(Location l) { W.emit("createBot", true, l); }
    public static void createPestControlTestBot2(Location l) { W.emit("createBot", false, l); }
}
