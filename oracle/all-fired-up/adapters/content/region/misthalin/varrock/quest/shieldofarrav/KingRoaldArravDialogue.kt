// Adapter: Shield of Arrav's King Roald file, a stand-in whose handle records itself. Not a port.
package content.region.misthalin.varrock.quest.shieldofarrav

import core.game.dialogue.DialogueFile

class KingRoaldArravDialogue : DialogueFile() {
    override fun handle(componentID: Int, buttonID: Int) {
        oracle.W.emit("fileHandle", "KingRoaldArravDialogue", stage, buttonID)
    }
}
