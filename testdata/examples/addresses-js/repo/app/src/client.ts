import axios from "axios";

export const forms = axios.create({ baseURL: "https://api.typeform.com" });
