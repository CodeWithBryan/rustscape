package core.game.node.entity;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.entity.skill.Skills;
/** Adapter: the skills and pulse manager ContentAPI's pinned bodies read. */
public abstract class Entity extends Node {
    private final Skills skills = new Skills();
    private final Player.PulseManager pulses = new Player.PulseManager();
    public Skills getSkills() { return skills; }
    public Player.PulseManager getPulseManager() { return pulses; }
}
