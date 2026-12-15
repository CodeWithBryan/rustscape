// Adapter: All Fired Up's (the quest's) King Roald file, a stand-in whose handle records itself. Not a port.
package content.region.misthalin.varrock.quest.allfiredup

import core.game.dialogue.DialogueFile

class KingRoaldAFUDialogue(val questStage: Int) : DialogueFile() {
    override fun handle(componentID: Int, buttonID: Int) {
        oracle.W.emit("fileHandle", "KingRoaldAFUDialogue", questStage, stage, buttonID)
    }
}
