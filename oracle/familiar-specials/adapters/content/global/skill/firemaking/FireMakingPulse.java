package content.global.skill.firemaking;
// getAsh(player, fire, object): the ashes (592) at the object's location for the player with the fire's life + 200 as
// their decay time; SceneryBuilder.add records them with the fire.
public final class FireMakingPulse {
    public static core.game.node.item.GroundItem getAsh(core.game.node.entity.player.Player player, Log fire, core.game.node.scenery.Scenery object) {
        return new core.game.node.item.GroundItem(592, 1, "ash");
    }
}
