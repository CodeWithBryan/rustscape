// Compile-only stand-in for NSDrezelDialogue (content/region/morytania/quest/naturespirit/NSDrezelDialogue.kt),
// Nature Spirit's DialogueFile that DrezelMonumentDialogue opens: its construction fails, so a case that reaches it
// records the failure instead of a conversation this kit does not model (Nature Spirit is not ported).
package content.region.morytania.quest.naturespirit

import core.game.dialogue.DialogueFile

class NSDrezelDialogue : DialogueFile() {
    init {
        throw IllegalStateException("NSDrezelDialogue is not modelled by the kit")
    }

    override fun handle(componentID: Int, buttonID: Int) {}
}
