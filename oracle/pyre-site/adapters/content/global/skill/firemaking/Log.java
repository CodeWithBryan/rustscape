package content.global.skill.firemaking;

/** Adapter: the logs' ids as Log declares them. Not a port. */
public enum Log {
    NORMAL(1511), ACHEY(2862), OAK(1521), WILLOW(1519), TEAK(6333), ARCTIC_PINE(10810), MAPLE(1517), MAHOGANY(6332),
    EUCALYPTUS(12581), YEW(1515), MAGIC(1513), CURSED_MAGIC(13567);
    private final int logId;
    Log(int logId) { this.logId = logId; }
    public int getLogId() { return logId; }
}
