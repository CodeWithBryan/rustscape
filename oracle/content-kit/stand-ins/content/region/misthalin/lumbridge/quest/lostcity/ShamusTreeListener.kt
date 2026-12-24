// Recording stand-in for ShamusTreeListener's companion (content/region/misthalin/lumbridge/quest/lostcity/
// ShamusTreeListener.kt), which ShamusDialogue calls: disappearShamus() (the static Shamus NPC made invisible),
// recorded as "disappearShamus". Not a port of the listener: its tree, its NPC and its pulse are the
// shamus-tree-listener corpus's.
package content.region.misthalin.lumbridge.quest.lostcity

import oracle.Rec

class ShamusTreeListener {
    companion object {
        @JvmStatic
        fun disappearShamus() {
            Rec.emit("disappearShamus")
        }
    }
}
