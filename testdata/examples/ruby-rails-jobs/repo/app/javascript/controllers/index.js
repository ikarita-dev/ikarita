// Registers the Stimulus controllers.
import { application } from "controllers/application";
import ReadingController from "controllers/reading_controller";

application.register("reading", ReadingController);
