// 超级命令系统

export interface CommandDef {
  prefix: string;
  name: string;
  description: string;
  usage: string;
  icon?: string;
}

// 命令定义
export const COMMANDS: CommandDef[] = [
  { prefix: "find", name: "文件搜索", description: "搜索文件", usage: "find *.docx" },
  { prefix: "jump", name: "快速跳转", description: "跳转到目录", usage: "jump D:\\dev" },
  { prefix: "cmd", name: "命令行", description: "运行命令", usage: "cmd ipconfig" },
  { prefix: "calc", name: "计算器", description: "计算表达式", usage: "calc 2+3" },
  { prefix: "kill", name: "结束进程", description: "结束指定进程", usage: "kill chrome" },
  { prefix: "env", name: "环境变量", description: "查看环境变量", usage: "env PATH" },
  { prefix: "ip", name: "IP地址", description: "查看本机IP", usage: "ip" },
  { prefix: "hash", name: "文件哈希", description: "计算文件哈希", usage: "hash file.txt" },
  { prefix: "encode", name: "编码", description: "Base64编码", usage: "encode hello" },
  { prefix: "decode", name: "解码", description: "Base64解码", usage: "decode aGVsbG8=" },
  { prefix: "json", name: "JSON格式化", description: "格式化JSON", usage: "json {}" },
  { prefix: "uuid", name: "UUID生成", description: "生成UUID", usage: "uuid" },
  { prefix: "ts", name: "时间戳", description: "时间戳转换", usage: "ts 1234567890" },
  { prefix: "color", name: "颜色预览", description: "预览颜色", usage: "color #ff0000" },
  { prefix: "qr", name: "二维码", description: "生成二维码", usage: "qr hello" },
];

export interface ParsedCommand {
  isCommand: boolean;
  command?: CommandDef;
  args?: string;
}

// 解析命令
export function parseCommand(input: string): ParsedCommand {
  const trimmed = input.trim();
  if (!trimmed) {
    return { isCommand: false };
  }

  // 检查是否匹配命令前缀
  for (const cmd of COMMANDS) {
    if (trimmed.toLowerCase().startsWith(cmd.prefix + " ")) {
      const args = trimmed.slice(cmd.prefix.length + 1).trim();
      return { isCommand: true, command: cmd, args };
    }
    // 精确匹配（无参数命令如 ip, uuid）
    if (trimmed.toLowerCase() === cmd.prefix) {
      return { isCommand: true, command: cmd, args: "" };
    }
  }

  return { isCommand: false };
}

// 获取命令建议（用于自动补全）
export function getCommandSuggestions(input: string): CommandDef[] {
  const trimmed = input.trim().toLowerCase();
  if (!trimmed) return [];
  
  return COMMANDS.filter(cmd => 
    cmd.prefix.startsWith(trimmed) || 
    cmd.name.includes(trimmed)
  );
}