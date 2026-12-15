// Adapter: Priest in Peril's King Roald file, a stand-in whose handle records itself. Not a port.
package content.region.misthalin.quest.priestinperil

import core.game.dialogue.DialogueFile

class KingRoaldPIPDialogue(val questStage: Int) : DialogueFile() {
    override fun handle(componentID: Int, buttonID: Int) {
        oracle.W.emit("fileHandle", "KingRoaldPIPDialogue", questStage, stage, buttonID)
    }
}
