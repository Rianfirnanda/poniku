import type { CalEvent } from "../../lib/calendar";

class CalState {
  events = $state<CalEvent[]>([]);
  loading = $state(false);
  error = $state("");
  key = $state("");
}

export const calState = new CalState();
