package content.global.skill.runecrafting

import core.game.world.map.Location

/** Adapter: the altars the runecrafting cape's dialogue names; not driven. */
class Ruin(val end: Location)
enum class Altar {
    AIR, MIND, WATER, EARTH, FIRE, BODY, COSMIC, CHAOS, ASTRAL, NATURE, LAW, DEATH, BLOOD;
    val ruin: Ruin? get() = null
}
