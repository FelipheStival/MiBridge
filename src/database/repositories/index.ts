import { ActivityRepository } from "./activity/activity.repository";
import { BackupRepository } from "./backup/backup.repository";
import { FaceRepository } from "./face/face.repository";
import { HistoryRepository } from "./history/history.repository";
import { WatchRepository } from "./watch/watch.repository";

export const repositories = {
	activity: new ActivityRepository(),
	backup: new BackupRepository(),
	faces: new FaceRepository(),
	history: new HistoryRepository(),
	watch: new WatchRepository(),
};
