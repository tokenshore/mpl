/**
 * Schema Validator - validates payloads against JSON Schema
 */

// Ajv's default export is the draft-07 validator. MPL's registry schemas and
// documentation declare JSON Schema 2020-12, so we must use the 2020-12 class
// explicitly -- otherwise 2020-12 schemas are silently validated as draft-07.
import Ajv2020 from 'ajv/dist/2020';
import type { ValidateFunction, ErrorObject } from 'ajv';
import addFormats from 'ajv-formats';

export interface ValidationError {
  path: string;
  message: string;
  keyword?: string;
}

export interface ValidationResult {
  valid: boolean;
  errors: ValidationError[];
}

export class SchemaValidator {
  private ajv: Ajv2020;
  private validators: Map<string, ValidateFunction>;

  constructor() {
    this.ajv = new Ajv2020({
      allErrors: true,
      verbose: true,
      strict: false,
      // 2020-12 treats `format` as an annotation rather than an assertion.
      // MPL's registry relies on `format`, so assert it explicitly and keep
      // behaviour aligned with the Rust core.
      validateFormats: true,
    });
    addFormats(this.ajv);
    this.validators = new Map();
  }

  /**
   * Register a schema for an SType
   */
  register(stype: string, schema: object | string): void {
    const schemaObj = typeof schema === 'string' ? JSON.parse(schema) : schema;

    // Add $id if not present
    if (!schemaObj.$id) {
      schemaObj.$id = `urn:stype:${stype}`;
    }

    const validate = this.ajv.compile(schemaObj);
    this.validators.set(stype, validate);
  }

  /**
   * Check if a schema is registered for the given SType
   */
  hasSchema(stype: string): boolean {
    return this.validators.has(stype);
  }

  /**
   * Validate a payload against an SType schema
   */
  validate(stype: string, payload: unknown): ValidationResult {
    const validate = this.validators.get(stype);
    if (!validate) {
      throw new Error(`No schema registered for SType: ${stype}`);
    }

    const valid = validate(payload);
    const errors = this.formatErrors(validate.errors);

    return { valid: !!valid, errors };
  }

  /**
   * Validate and throw if invalid
   */
  validateOrThrow(stype: string, payload: unknown): void {
    const result = this.validate(stype, payload);
    if (!result.valid) {
      throw new SchemaValidationError(stype, result.errors);
    }
  }

  /**
   * Get all registered STypes
   */
  registeredStypes(): string[] {
    return Array.from(this.validators.keys());
  }

  /**
   * Format AJV errors into our error format
   */
  private formatErrors(errors: ErrorObject[] | null | undefined): ValidationError[] {
    if (!errors) return [];

    return errors.map((err) => ({
      path: err.instancePath || '/',
      message: err.message || 'Validation failed',
      keyword: err.keyword,
    }));
  }
}

export class SchemaValidationError extends Error {
  readonly stype: string;
  readonly validationErrors: ValidationError[];

  constructor(stype: string, errors: ValidationError[]) {
    const messages = errors.map((e) => `${e.path}: ${e.message}`).join(', ');
    super(`Schema validation failed for ${stype}: ${messages}`);
    this.name = 'SchemaValidationError';
    this.stype = stype;
    this.validationErrors = errors;
  }
}
