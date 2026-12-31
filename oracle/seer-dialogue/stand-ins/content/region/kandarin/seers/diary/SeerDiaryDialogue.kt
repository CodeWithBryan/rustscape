// An inert stand-in for SeerDiaryDialogue (the Seers' Village diary talk, not ported): its first handle ends the
// dialogue. Not a port of SeerDiaryDialogue.
package content.region.kandarin.seers.diary

import core.game.dialogue.DialogueFile

class SeerDiaryDialogue : DialogueFile() {
    override fun handle(componentID: Int, buttonID: Int) {
        end()
    }
}
