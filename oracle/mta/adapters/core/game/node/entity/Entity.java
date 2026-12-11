package core.game.node.entity;
import core.game.node.Node;
import core.game.world.map.Location;
public abstract class Entity extends Node {
    public Entity(int id, Location l) { super(id, l); }
    public void teleport(Location l) { }
}
