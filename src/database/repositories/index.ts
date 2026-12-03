import { ActivityRepository } from "./activity/activity.repository";
import { FaceRepository } from "./face/face.repository";
import { HistoryRepository } from "./history/history.repository";
import { WatchRepository } from "./watch/watch.repository";

export const repositories = {
	activity: new ActivityRepository(),
	faces: new FaceRepository(),
	history: new HistoryRepository(),
	watch: new WatchRepository(),
};
