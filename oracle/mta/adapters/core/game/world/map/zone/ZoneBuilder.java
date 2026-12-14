package core.game.world.map.zone;
import oracle.W;
public final class ZoneBuilder { public static void configure(MapZone zone) { W.emit("configure", zone.getName()); zone.configure(); } }
