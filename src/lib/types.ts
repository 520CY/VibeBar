export type HookEventName =
	| 'SessionStart'
	| 'SessionEnd'
	| 'PreToolUse'
	| 'PostToolUse'
	| 'PermissionRequest'
	| 'Notification'
	| 'Stop'
	| 'StopFailure'
	| 'TaskCreated'
	| 'TaskCompleted'
	| 'SubagentStart'
	| 'SubagentStop';

export type AgentType = 'claude_code' | 'gemini' | 'codex' | 'cursor' | 'opencode';

export type SessionStatus =
	| 'running'
	| 'waiting_approval'
	| 'waiting_answer'
	| 'paused'
	| 'done'
	| 'failed'
	| 'idle';

export type InteractionType = 'permission' | 'question';

export interface HookEvent {
	session_id: string;
	cwd: string;
	hook_event_name: HookEventName;
	permission_mode?: string;
	tool_name?: string;
	tool_input?: Record<string, any>;
	tool_use_id?: string;
	source?: string;
	model?: string;
	transcript_path?: string;
}

export interface TerminalInfo {
	app: string;
	tty?: string;
	window_id?: string;
	tab_id?: string;
	cwd: string;
}

export interface PendingInteraction {
	id: string;
	interaction_type: InteractionType;
	event: HookEvent;
	received_at: string;
}

export interface TimelineEvent {
	timestamp: string;
	event_type: string;
	title: string;
	description?: string;
}

export interface AgentSession {
	id: string;
	agent_type: AgentType;
	status: SessionStatus;
	title: string;
	current_step?: string;
	pending_interaction?: PendingInteraction;
	terminal_info?: TerminalInfo;
	started_at: string;
	last_event_at: string;
	event_count: number;
	timeline: TimelineEvent[];
}

export interface ModelCost {
	model: string;
	input_tokens: number;
	output_tokens: number;
	cost_usd: number;
}

export interface CostSummary {
	total_input_tokens: number;
	total_output_tokens: number;
	total_tokens: number;
	estimated_cost_usd: number;
	model_breakdown: ModelCost[];
}
