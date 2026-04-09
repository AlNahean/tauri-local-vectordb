CREATE TABLE `documents` (
	`id` text PRIMARY KEY NOT NULL,
	`name` text NOT NULL,
	`path` text NOT NULL,
	`type` text NOT NULL,
	`project_id` text NOT NULL,
	`date_created` text DEFAULT (DATETIME('now')) NOT NULL,
	`date_added` text DEFAULT (DATETIME('now')) NOT NULL,
	FOREIGN KEY (`project_id`) REFERENCES `projects`(`id`) ON UPDATE no action ON DELETE cascade
);
--> statement-breakpoint
CREATE UNIQUE INDEX `documents_id_unique` ON `documents` (`id`);--> statement-breakpoint
CREATE TABLE `embeddings_metadata` (
	`id` text PRIMARY KEY NOT NULL,
	`embedding_rowid` integer NOT NULL,
	`document_id` text NOT NULL,
	`chunk_text` text NOT NULL,
	`chunk_index` integer NOT NULL,
	FOREIGN KEY (`document_id`) REFERENCES `documents`(`id`) ON UPDATE no action ON DELETE cascade
);
--> statement-breakpoint
CREATE UNIQUE INDEX `embeddings_metadata_id_unique` ON `embeddings_metadata` (`id`);--> statement-breakpoint
CREATE TABLE `projects` (
	`id` text PRIMARY KEY NOT NULL,
	`name` text NOT NULL,
	`color` text NOT NULL,
	`description` text,
	`date_created` text DEFAULT (DATETIME('now')) NOT NULL
);
--> statement-breakpoint
CREATE UNIQUE INDEX `projects_id_unique` ON `projects` (`id`);