package core.game.node.entity.player;

import core.game.node.entity.Entity;

public class Player extends Entity {
    public String getUsername() { return (String) oracle.W.state.get("username"); }
    public void debug(String message) { oracle.W.emit("debug", message); }
}
