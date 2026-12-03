CREATE TABLE `activity_files` (
	`watch_id` integer NOT NULL,
	`file_id` blob NOT NULL,
	`recorded_at` integer NOT NULL,
	`content` blob NOT NULL,
	`received_at` integer NOT NULL,
	PRIMARY KEY(`watch_id`, `file_id`),
	FOREIGN KEY (`watch_id`) REFERENCES `watches`(`id`) ON UPDATE no action ON DELETE cascade
);
--> statement-breakpoint
CREATE TABLE `daily_summaries` (
	`watch_id` integer NOT NULL,
	`recorded_at` integer NOT NULL,
	`steps` integer,
	`active_calories` integer,
	`calories` integer,
	`standing_hours` integer,
	`heart_resting` integer,
	`heart_min` integer,
	`heart_max` integer,
	`heart_avg` integer,
	`stress_avg` integer,
	`spo2_avg` integer,
	PRIMARY KEY(`watch_id`, `recorded_at`),
	FOREIGN KEY (`watch_id`) REFERENCES `watches`(`id`) ON UPDATE no action ON DELETE cascade
);
--> statement-breakpoint
CREATE TABLE `sleep_nights` (
	`id` integer PRIMARY KEY NOT NULL,
	`watch_id` integer NOT NULL,
	`started_at` integer NOT NULL,
	`ended_at` integer NOT NULL,
	`total_minutes` integer,
	`awake_minutes` integer,
	`light_minutes` integer,
	`rem_minutes` integer,
	`deep_minutes` integer,
	FOREIGN KEY (`watch_id`) REFERENCES `watches`(`id`) ON UPDATE no action ON DELETE cascade
);
--> statement-breakpoint
CREATE UNIQUE INDEX `uq_sleep_nights_watch_start` ON `sleep_nights` (`watch_id`,`started_at`);--> statement-breakpoint
CREATE TABLE `sleep_stages` (
	`night_id` integer NOT NULL,
	`position` integer NOT NULL,
	`stage` integer NOT NULL,
	`minutes` integer NOT NULL,
	PRIMARY KEY(`night_id`, `position`),
	FOREIGN KEY (`night_id`) REFERENCES `sleep_nights`(`id`) ON UPDATE no action ON DELETE cascade
);
--> statement-breakpoint
CREATE TABLE `spo2_readings` (
	`watch_id` integer NOT NULL,
	`recorded_at` integer NOT NULL,
	`value` integer NOT NULL,
	PRIMARY KEY(`watch_id`, `recorded_at`),
	FOREIGN KEY (`watch_id`) REFERENCES `watches`(`id`) ON UPDATE no action ON DELETE cascade
);
--> statement-breakpoint
CREATE TABLE `watch_faces` (
	`id` text PRIMARY KEY NOT NULL,
	`name` text NOT NULL,
	`created_at` integer NOT NULL,
	`bin` blob NOT NULL,
	`preview` blob NOT NULL,
	`design` text
);
--> statement-breakpoint
CREATE TABLE `watches` (
	`id` integer PRIMARY KEY NOT NULL,
	`address` text NOT NULL,
	`name` text NOT NULL
);
--> statement-breakpoint
CREATE UNIQUE INDEX `watches_address_unique` ON `watches` (`address`);--> statement-breakpoint
CREATE TABLE `workouts` (
	`watch_id` integer NOT NULL,
	`started_at` integer NOT NULL,
	`ended_at` integer NOT NULL,
	`sport` integer NOT NULL,
	`sport_code` integer,
	`active_seconds` integer,
	`calories` integer,
	`calories_total` integer,
	`heart_avg` integer,
	`heart_max` integer,
	`heart_min` integer,
	`heart_per_second` blob,
	PRIMARY KEY(`watch_id`, `started_at`, `sport`),
	FOREIGN KEY (`watch_id`) REFERENCES `watches`(`id`) ON UPDATE no action ON DELETE cascade
);
