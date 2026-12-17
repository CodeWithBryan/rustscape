package core.game.node.entity.player;

import java.util.HashSet;
import java.util.Set;

/** A player: the ids its equipment declares. */
public class Player extends core.game.node.entity.Entity {
    public final Set<Integer> equipment = new HashSet<>();
    public Player(String key) { super(key); }
}
