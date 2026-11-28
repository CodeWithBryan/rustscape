package oracle.zoneclaims;

import core.game.interaction.Option;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.system.config.ServerConfigParser;
import core.game.world.GameWorld;
import core.game.world.map.Region;
import core.game.world.map.RegionManager;
import core.game.world.map.zone.MapZone;
import core.game.world.map.zone.RegionZone;
import core.game.world.map.zone.ZoneBorders;

import java.io.File;
import java.lang.reflect.Field;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;

/**
 * Boots the unmodified original as Server.main does (without its networking, console reader and worker thread) and
 * lists every zone its start-up registered in a region, in each region's list order, with the zone's borders and the
 * class that declares the MapZone.interact the zone answers ZoneMonitor.interact with.
 */
public final class ZoneClaims {
    static Object field(Class<?> owner, Object target, String name) throws Exception {
        Field f = owner.getDeclaredField(name);
        f.setAccessible(true);
        return f.get(target);
    }

    static String borders(ZoneBorders b) throws Exception {
        StringBuilder s = new StringBuilder();
        s.append(b.getSouthWestX()).append(' ').append(b.getSouthWestY()).append(' ').append(b.getNorthEastX()).append(' ')
            .append(b.getNorthEastY()).append(' ').append(b.getPlane()).append(' ')
            .append((boolean) field(ZoneBorders.class, b, "zeroPlaneCheck") ? 1 : 0);
        List<ZoneBorders> exceptions = b.getExceptions();
        if (exceptions != null) {
            for (ZoneBorders e : exceptions) {
                // The row format is flat: an exception with its own exceptions could not be told apart from a sibling.
                if (e.getExceptions() != null && !e.getExceptions().isEmpty()) {
                    throw new IllegalStateException("nested zone border exception " + e);
                }
                s.append(" except ").append(borders(e));
            }
        }
        return s.toString();
    }

    public static void main(String[] args) throws Throwable {
        ServerConfigParser.INSTANCE.parse("worldprops" + File.separator + "default.conf");
        GameWorld.prompt(false);
        TreeMap<Integer, Region> regions = new TreeMap<>(RegionManager.getRegionCache());
        StringBuilder out = new StringBuilder();
        out.append("# region index class name interact-declared-by swX swY neX neY plane zeroPlaneCheck [except ...]\n");
        for (Map.Entry<Integer, Region> e : regions.entrySet()) {
            List<RegionZone> zones = e.getValue().getRegionZones();
            for (int i = 0; i < zones.size(); i++) {
                RegionZone z = zones.get(i);
                MapZone zone = z.getZone();
                Class<?> declaring = zone.getClass().getMethod("interact", Entity.class, Node.class, Option.class).getDeclaringClass();
                out.append(e.getKey()).append(' ').append(i).append(' ').append(zone.getClass().getName()).append(' ')
                    .append(String.valueOf(zone.getName()).replace(' ', '_')).append(' ').append(declaring.getName()).append(' ')
                    .append(borders(z.getBorders())).append('\n');
            }
        }
        Files.write(Paths.get(args[0]), out.toString().getBytes(StandardCharsets.UTF_8));
        System.exit(0);
    }
}
