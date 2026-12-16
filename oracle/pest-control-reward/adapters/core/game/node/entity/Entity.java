package core.game.node.entity;

import core.game.node.Node;
import core.game.node.entity.skill.Skills;

/** Adapter: an entity with its skills. */
public class Entity extends Node {
    public final Skills skills = new Skills();
    public Entity(String name) { super(name); }
    public Skills getSkills() { return skills; }
}
