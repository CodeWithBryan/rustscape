package content.global.skill.firemaking

import org.rs09.consts.Items

/** Adapter: FiremakingListener's `bows`, as the original declares them. Not a port. */
class FiremakingListener {
    companion object {
        val bows = intArrayOf(
            Items.SHORTBOW_841,        Items.LONGBOW_839,        Items.OAK_SHORTBOW_843,   Items.OAK_LONGBOW_845,
            Items.WILLOW_SHORTBOW_849, Items.WILLOW_LONGBOW_847, Items.MAPLE_SHORTBOW_853, Items.MAPLE_LONGBOW_851,
            Items.YEW_SHORTBOW_857,    Items.YEW_LONGBOW_855,    Items.MAGIC_SHORTBOW_861, Items.MAGIC_LONGBOW_859
        )
    }
}
