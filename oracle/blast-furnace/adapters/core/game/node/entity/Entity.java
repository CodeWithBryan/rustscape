package core.game.node.entity;

import core.game.node.Node;
import core.game.node.entity.skill.Skills;
import core.game.world.map.Location;
import oracle.PulseManager;

/** Adapter: an entity labelled for the trace. */
public class Entity extends Node {
    public final String name;

    public Entity(String name, int id, Location location) {
        super(id, location);
        this.name = name;
    }

    public Skills getSkills() {
        return new Skills(name);
    }

    public PulseManager getPulseManager() {
        return new PulseManager(name);
    }
}
