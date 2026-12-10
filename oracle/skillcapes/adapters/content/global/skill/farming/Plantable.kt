package content.global.skill.farming

/** Adapter: the seed draw compiles against these; it is not driven (Array.random()). */
enum class PatchType { ALLOTMENT, FRUIT_TREE_PATCH, TREE_PATCH, SPIRIT_TREE_PATCH }
enum class Plantable(val itemID: Int, val applicablePatch: PatchType) {
    SCARECROW(6059, PatchType.ALLOTMENT),
    POTATO_SEED(5318, PatchType.ALLOTMENT)
}
