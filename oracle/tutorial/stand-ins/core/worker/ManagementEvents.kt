// Recording stand-in for ManagementEvents.publish(event): recorded "publish" with the event's description.
package core.worker
object ManagementEvents {
    @JvmStatic fun publish(event: Any) { oracle.Rec.emit("publish", event.toString()) }
}
