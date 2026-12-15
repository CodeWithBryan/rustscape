// Stand-in for FarmingPatch (content/global/skill/farming/FarmingPatch.kt): its constants inserted from the pinned
// source (each with its varbit and PatchType, the unchanged PatchType.kt compiled with the port), and getPatchFor
// recorded as "FarmingPatch.getPatchFor" (the patch's name, addPatch) and answered with a kit Patch of this patch,
// whose state comes from the case's "patches" (patch name -> {"plantable": bool, "grown": bool}). The CropGrowth
// timer, the patch map and the scenery definitions are not modelled: the farming corpus (fixtures/farming) pins the
// real getPatchFor and Patch.
package content.global.skill.farming

import core.game.node.entity.player.Player

enum class FarmingPatch(val varbit: Int, val type: PatchType) {
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: S_FALADOR_ALLOTMENT_NW( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: S_FALADOR_ALLOTMENT_SE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: CATHERBY_ALLOTMENT_N( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: CATHERBY_ALLOTMENT_S( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: ARDOUGNE_ALLOTMENT_S( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: ARDOUGNE_ALLOTMENT_N( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: PORT_PHAS_ALLOTMENT_NW( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: PORT_PHAS_ALLOTMENT_SE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: HARMONY_ISLAND_ALLOTMENT( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: CATHERBY_HERB_CE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: S_FALADOR_HERB_NE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: ARDOUGNE_HERB_CE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: PORT_PHAS_HERB_NE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: TROLL_STRONGHOLD_HERB( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: S_FALADOR_FLOWER_C( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: CATHERBY_FLOWER_C( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: ARDOUGNE_FLOWER_C( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: PORT_PHAS_FLOWER_C( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: WILDERNESS_FLOWER( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: N_FALADOR_TREE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: TAVERLY_TREE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: GNOME_STRONGHOLD_TREE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: LUMBRIDGE_TREE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: VARROCK_TREE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: GNOME_STRONGHOLD_FRUIT_TREE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: CATHERBY_FRUIT_TREE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: TREE_GNOME_VILLAGE_FRUIT_TREE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: BRIMHAVEN_FRUIT_TREE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: LLETYA_FRUIT_TREE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: ENTRANA_HOPS( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: LUMBRIDGE_HOPS( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: MCGRUBOR_HOPS( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: YANILLE_HOPS( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: CHAMPIONS_GUILD_BUSH( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: RIMMINGTON_BUSH( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: ARDOUGNE_BUSH( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: ETCETERIA_BUSH( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: ETCETERIA_SPIRIT_TREE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: PORT_SARIM_SPIRIT_TREE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: KARAMJA_SPIRIT_TREE( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: DRAYNOR_BELLADONNA( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: CANIFIS_MUSHROOM( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: ALKHARID_CACTUS( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: EVIL_TURNIP( */
 /* ORIGINAL_LINE content/global/skill/farming/FarmingPatch.kt :: CALQUAT_TREE( */

    @JvmOverloads
    fun getPatchFor(player: Player, addPatch: Boolean = true): Patch {
        oracle.Rec.emit("FarmingPatch.getPatchFor", name, addPatch)
        return Patch(player, this)
    }
}
