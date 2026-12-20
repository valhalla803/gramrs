export interface ParamDoc {
  name: string;
  type: string;
  default: string | null;
  required: boolean;
}

export interface MethodDoc {
  name: string;
  category: string;
  is_async: boolean;
  signature: string;
  params: ParamDoc[];
  returns: string;
  doc: string;
  example: string;
  source: 'rust' | 'python';
}

export interface TypeFieldDoc {
  name: string;
  type: string;
}

export interface TypeMethodDoc {
  name: string;
  is_async: boolean;
  signature: string;
  doc: string;
}

export interface TypeDoc {
  name: string;
  doc: string;
  fields: TypeFieldDoc[];
  methods: TypeMethodDoc[];
}

export interface FunctionDoc {
  name: string;
  is_async: boolean;
  signature: string;
  params: ParamDoc[];
  returns: string;
  doc: string;
}

export interface HandlerDoc {
  name: string;
  doc: string;
}

export interface FilterDoc {
  name: string;
  kind: 'built-in' | 'factory';
  signature: string;
  doc?: string;
}

export interface EnumMemberDoc {
  name: string;
  value: string;
}

export interface EnumDoc {
  name: string;
  members: EnumMemberDoc[];
}

export interface ErrorDoc {
  name: string;
  base: string;
  doc: string;
}


export interface DbMethodDoc {
  name: string;
  signature: string;
  returns: string;
  doc: string;
  is_static: boolean;
}

export interface DbClassDoc {
  name: string;
  base: string;
  doc: string;
  properties: TypeFieldDoc[];
  methods: DbMethodDoc[];
}

export interface DbSectionDoc {
  classes: DbClassDoc[];
  functions: FunctionDoc[];
}

export interface ApiDocsData {
  meta: {
    name: string;
    version: string;
    layer: number;
    repo: string;
    pypi: string;
    counts: {
      methods: number;
      types: number;
      handlers: number;
      filters: number;
      enums: number;
      errors: number;
      functions: number;
      tl_functions: number;
      tl_constructors: number;
      db: number;
      http: number;
      crypto?: number;
      browser?: number;
    };
  };
  categories: string[];
  methods: MethodDoc[];
  types: TypeDoc[];
  functions: FunctionDoc[];
  handlers: HandlerDoc[];
  filters: FilterDoc[];
  enums: EnumDoc[];
  errors: ErrorDoc[];
  db: DbSectionDoc;
  http: DbSectionDoc;
  crypto?: DbSectionDoc;
  browser?: DbSectionDoc;
}

export interface TlParam {
  name: string;
  type: string;
  optional: boolean;
  flag: string | null;
}

export interface TlEntry {
  id: string;
  name: string;
  short: string;
  ns: string;
  ret: string;
  params: TlParam[];
  raw: string;
}

export interface TlSchemaData {
  layer: number;
  function_namespaces: string[];
  constructor_namespaces: string[];
  functions: TlEntry[];
  constructors: TlEntry[];
}
