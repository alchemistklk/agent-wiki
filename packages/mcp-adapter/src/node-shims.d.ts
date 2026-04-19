declare module "node:assert/strict" {
  const assert: {
    equal(actual: unknown, expected: unknown): void;
    deepEqual(actual: unknown, expected: unknown): void;
  };

  export default assert;
}

declare module "node:test" {
  type TestFn = () => void | Promise<void>;

  function test(name: string, fn: TestFn): void;

  export default test;
}
