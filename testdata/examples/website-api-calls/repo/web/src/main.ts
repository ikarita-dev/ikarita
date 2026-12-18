import { forecast } from "./forecast";
import { list } from "./list";
import { rename } from "./admin";
import { load } from "./cdn";

forecast("?day=1");
list();
rename();
load();
