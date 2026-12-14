package core.game.node.entity.player;

import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.Inv;
import oracle.W;

/** Adapter: a declared player (players.<name> of the case state). */
public class Player extends Entity {
    public Player(String name) {
        super(name, -1, null);
    }

    @Override
    public Location getLocation() {
        return W.toLoc(W.player(name).get("loc"));
    }

    public Details getDetails() {
        return new Details(W.num(W.player(name).get("uid")));
    }

    public Inv getInventory() {
        return new Inv(name);
    }

    public Settings getSettings() {
        return new Settings(name);
    }

    public static final class Details {
        private final int uid;

        Details(int uid) {
            this.uid = uid;
        }

        public int getUid() {
            return uid;
        }
    }

    public static final class Settings {
        private final String name;

        Settings(String name) {
            this.name = name;
        }

        public double getRunEnergy() {
            return ((Number) W.player(name).get("energy")).doubleValue();
        }

        @SuppressWarnings("unchecked")
        public void setRunEnergy(double value) {
            W.player(name).put("energy", value);
            W.emit("runEnergy", name, value);
        }
    }
}
