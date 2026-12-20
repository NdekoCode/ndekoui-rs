import { ndekouiRequire } from './paths.mjs';
import { MODULES, REACT_EXPORTS } from './table.mjs';
import {
  BOOLEAN_ATTRIBUTES, REACT_ATTRIBUTES, commentLines, cssProperty, dioxusAttribute, formatText, ident,
  jsxText, localName, pascal, rustString, screaming, singularPascal, snake, takesPixels, variantName,
} from './names.mjs';

const require = ndekouiRequire;
const ts = require('typescript');
const K = ts.SyntaxKind;
const { clsx } = require('clsx');
const { extendTailwindMerge } = require('tailwind-merge');

const mergeClasses = extendTailwindMerge({
  extend: {
    classGroups: {
      'border-w': ['hairline-border'],
      'border-w-b': ['hairline-b'],
      'border-w-t': ['hairline-t'],
      'border-w-l': ['hairline-l'],
      'border-w-r': ['hairline-r'],
      'border-w-x': ['hairline-x'],
      'border-w-y': ['hairline-y'],
      'divide-y': ['hairline-divide-y'],
      'divide-x': ['hairline-divide-x'],
      'ring-w': ['hairline-ring'],
    },
  },
});

function mergedClasses(texts) {
  const joined = clsx(texts);
  return mergeClasses(joined);
}

export class Skip extends Error {
  constructor(reason, missing = []) {
    super(reason);
    this.reason = reason;
    this.missing = missing;
  }
}

export class ReactiveProp extends Skip {
  constructor(component, prop) {
    super(`${prop} on ${component} follows state`);
    this.reactiveProp = `${component}.${prop}`;
  }
}

export class FloatParam extends Skip {
  constructor(key) {
    super(`${key} takes a float`);
    this.floatParam = key;
  }
}

export class OwnedTextProp extends Skip {
  constructor(component, prop) {
    super(`${prop} on ${component} set to a String`);
    this.ownedTextProp = `${component}.${prop}`;
  }
}

export class OwnedListProp extends OwnedTextProp {
  constructor(component, prop) {
    super(component, prop);
    this.reason = `${prop} on ${component} set to an owned list`;
  }
}

export class HashedEnum extends Skip {
  constructor(name) {
    super(`${name} keys rows in another file`);
    this.hashedEnum = name;
  }
}

const TRACES_SKIPS = process.env.TRANSLATE_TRACE === '1';

function skip(reason) {
  const failure = new Skip(reason);
  if (TRACES_SKIPS) {
    console.error(failure.stack);
  }
  throw failure;
}

function markCapturedUsed(binding) {
  let current = binding;
  while (current !== undefined && current.isCaptured === true) {
    current.used = true;
    current = current.outer;
  }
}

const NUMBER_LISTS = new Set(['vec:i32', 'vec:f64', 'vec:usize']);

function isEmptyTypedList(declaration) {
  const initializer = declaration.initializer;
  const isList = initializer !== undefined && ts.isArrayLiteralExpression(unwrap(initializer));
  const isEmpty = isList && unwrap(initializer).elements.length === 0;
  const hasListType = declaration.type !== undefined && ts.isArrayTypeNode(declaration.type);
  return isEmpty && hasListType;
}

function hasContinue(node) {
  if (ts.isContinueStatement(node)) {
    return true;
  }
  return ts.forEachChild(node, hasContinue) === true;
}

function kindName(node) {
  return K[node.kind];
}

const MEMO_WRAPPERS = new Set(['memo', 'useCallback', 'useMemo']);

function withoutMemoWrappers(fileName, text) {
  let current = text;
  for (;;) {
    const source = ts.createSourceFile(fileName, current, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
    const wrappers = reactWrapperNames(source);
    if (wrappers.size === 0) {
      return current;
    }
    const edits = memoWrapperEdits(source, wrappers);
    if (edits.length === 0) {
      return withoutUnusedWrapperImports(source, wrappers);
    }
    edits.sort((first, second) => second.start - first.start);
    for (const edit of edits) {
      const before = current.slice(0, edit.start);
      const after = current.slice(edit.end);
      current = `${before}${edit.text}${after}`;
    }
  }
}

function reactWrapperNames(source) {
  const names = new Map();
  for (const statement of source.statements) {
    const isReactImport = ts.isImportDeclaration(statement) && statement.moduleSpecifier.text === 'react';
    if (!isReactImport) {
      continue;
    }
    const bindings = statement.importClause?.namedBindings;
    const isNamed = bindings !== undefined && ts.isNamedImports(bindings);
    if (!isNamed) {
      continue;
    }
    for (const element of bindings.elements) {
      const exported = (element.propertyName ?? element.name).text;
      if (MEMO_WRAPPERS.has(exported)) {
        names.set(element.name.text, exported);
      }
    }
  }
  return names;
}

function memoWrapperEdits(source, wrappers) {
  const edits = [];
  const visit = (node) => {
    const edit = memoWrapperEdit(node, source, wrappers);
    if (edit !== null) {
      edits.push(edit);
      return;
    }
    ts.forEachChild(node, visit);
  };
  visit(source);
  return edits;
}

function memoWrapperEdit(node, source, wrappers) {
  if (ts.isVariableStatement(node)) {
    return memoComponentEdit(node, source, wrappers);
  }
  const isCall = ts.isCallExpression(node) && ts.isIdentifier(node.expression);
  if (!isCall) {
    return null;
  }
  const wrapper = wrappers.get(node.expression.text);
  const isHookWrapper = wrapper === 'useCallback' || wrapper === 'useMemo';
  const isWholeValue = isWholeValueSlot(node);
  const hasDeps = node.arguments.length === 2;
  const isWritable = isHookWrapper && isWholeValue && hasDeps;
  if (!isWritable) {
    return null;
  }
  const [first] = node.arguments;
  const start = node.getStart(source);
  if (wrapper === 'useCallback') {
    const isFunction = ts.isArrowFunction(first) || ts.isFunctionExpression(first);
    if (!isFunction) {
      return null;
    }
    return { start, end: node.end, text: first.getText(source) };
  }
  const value = memoValueOf(first);
  if (value === null) {
    return null;
  }
  return { start, end: node.end, text: value.getText(source) };
}

function memoComponentEdit(statement, source, wrappers) {
  const declarations = statement.declarationList.declarations;
  if (declarations.length !== 1) {
    return null;
  }
  const [declaration] = declarations;
  const initializer = declaration.initializer;
  const isCall = initializer !== undefined && ts.isCallExpression(initializer) && ts.isIdentifier(initializer.expression);
  if (!isCall) {
    return null;
  }
  const isMemo = wrappers.get(initializer.expression.text) === 'memo';
  const hasOneArgument = initializer.arguments.length === 1;
  if (!isMemo || !hasOneArgument) {
    return null;
  }
  const [component] = initializer.arguments;
  const isFunction = ts.isFunctionExpression(component) && component.name !== undefined;
  const isNamedName = ts.isIdentifier(declaration.name);
  if (!isFunction || !isNamedName) {
    return null;
  }
  const isSameName = component.name.text === declaration.name.text;
  if (!isSameName) {
    return null;
  }
  const modifiers = ts.getModifiers(statement) ?? [];
  const isExported = modifiers.some((modifier) => modifier.kind === K.ExportKeyword);
  let prefix = '';
  if (isExported) {
    prefix = 'export ';
  }
  const text = `${prefix}${component.getText(source)}`;
  return { start: statement.getStart(source), end: statement.end, text };
}

function isWholeValueSlot(call) {
  const parent = call.parent;
  const isDeclared = ts.isVariableDeclaration(parent) && parent.initializer === call;
  const isReturned = ts.isReturnStatement(parent) && parent.expression === call;
  return isDeclared || isReturned;
}

function memoValueOf(node) {
  const isArrow = ts.isArrowFunction(node) && node.parameters.length === 0;
  if (!isArrow) {
    return null;
  }
  const body = node.body;
  if (!ts.isBlock(body)) {
    return body;
  }
  const [only] = body.statements;
  const isOneReturn = body.statements.length === 1 && ts.isReturnStatement(only);
  if (!isOneReturn) {
    return null;
  }
  return only.expression ?? null;
}

function withoutUnusedWrapperImports(source, wrappers) {
  const read = new Set();
  const visit = (node) => {
    if (ts.isImportDeclaration(node)) {
      return;
    }
    const isWrapperName = ts.isIdentifier(node) && wrappers.has(node.text);
    if (isWrapperName) {
      read.add(node.text);
    }
    ts.forEachChild(node, visit);
  };
  visit(source);
  const text = source.text;
  for (const statement of source.statements) {
    const isReactImport = ts.isImportDeclaration(statement) && statement.moduleSpecifier.text === 'react';
    if (!isReactImport) {
      continue;
    }
    const bindings = statement.importClause?.namedBindings;
    const isNamed = bindings !== undefined && ts.isNamedImports(bindings);
    if (!isNamed) {
      continue;
    }
    const kept = bindings.elements.filter((element) => {
      const isWrapper = wrappers.has(element.name.text);
      return !isWrapper || read.has(element.name.text);
    });
    const dropsNothing = kept.length === bindings.elements.length;
    if (dropsNothing) {
      continue;
    }
    const keptTexts = kept.map((element) => element.getText(source));
    let replacement = '';
    let start = statement.getStart(source);
    let end = statement.end;
    if (kept.length > 0) {
      replacement = `{ ${keptTexts.join(', ')} }`;
      start = bindings.getStart(source);
      end = bindings.end;
    }
    const before = text.slice(0, start);
    const after = text.slice(end);
    return `${before}${replacement}${after}`;
  }
  return text;
}

function namedImports(statement) {
  const names = [];
  const bindings = statement.importClause?.namedBindings;
  const isNamed = bindings !== undefined && ts.isNamedImports(bindings);
  if (!isNamed) {
    return names;
  }
  for (const element of bindings.elements) {
    names.push(element.name.text);
  }
  return names;
}

function lookCode(look, transition) {
  const fields = [...look.fields];
  const hasOpacityTransition = transition !== null && transition.opacity !== undefined;
  const takesOpacityTransition = hasOpacityTransition && look.setsOpacity;
  if (takesOpacityTransition) {
    fields.push(`opacity_transition: Some(${transition.opacity})`);
  }
  fields.push('..Target::NONE');
  return `Target { ${fields.join(', ')} }`;
}

function callsOneOf(node, functions) {
  const isCall = ts.isCallExpression(node) && ts.isIdentifier(node.expression);
  if (!isCall) {
    return false;
  }
  return functions.has(node.expression.text);
}

function importerFileSpecs(importer) {
  const source = ts.createSourceFile(importer.file, importer.source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const takenNames = new Set();
  let motionName = null;
  for (const statement of source.statements) {
    if (!ts.isImportDeclaration(statement)) {
      continue;
    }
    const specifier = statement.moduleSpecifier.text;
    const namesModule = importer.specifiers.includes(specifier);
    if (namesModule) {
      for (const name of namedImports(statement)) {
        takenNames.add(name);
      }
    }
    const isMotion = specifier === 'motion/react';
    if (isMotion) {
      const names = namedImports(statement);
      const hasMotion = names.includes('motion');
      if (hasMotion) {
        motionName = 'motion';
      }
    }
  }
  const specs = [];
  if (motionName === null) {
    return specs;
  }
  const variantNames = new Set();
  const findVariants = (node) => {
    const isDeclaration = ts.isVariableDeclaration(node) && ts.isIdentifier(node.name);
    const isTaken = isDeclaration && node.initializer !== undefined && callsOneOf(unwrap(node.initializer), takenNames);
    if (isTaken) {
      variantNames.add(node.name.text);
    }
    ts.forEachChild(node, findVariants);
  };
  findVariants(source);
  const playsModuleLooks = (expression) => {
    const inner = unwrap(expression);
    const isNamedVariants = ts.isIdentifier(inner) && variantNames.has(inner.text);
    const isCalled = callsOneOf(inner, takenNames);
    return isNamedVariants || isCalled;
  };
  const visit = (node) => {
    const isElement = ts.isJsxOpeningElement(node) || ts.isJsxSelfClosingElement(node);
    const tag = node.tagName;
    const isMotionTag = isElement && ts.isPropertyAccessExpression(tag) && ts.isIdentifier(tag.expression);
    const isMotionElement = isMotionTag && tag.expression.text === motionName;
    if (isMotionElement) {
      const spec = importerElementSpec(node, source, playsModuleLooks);
      if (spec !== null) {
        specs.push(spec);
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(source);
  return specs;
}

function importerElementSpec(opening, source, playsModuleLooks) {
  const spec = { initial: null, animate: null, exit: null, transition: null };
  let takesModuleLooks = false;
  for (const attribute of opening.attributes.properties) {
    if (ts.isJsxSpreadAttribute(attribute)) {
      continue;
    }
    const name = attribute.name.getText(source);
    const initializer = attribute.initializer;
    const expression = initializer?.expression;
    if (name === 'variants') {
      takesModuleLooks = expression !== undefined && playsModuleLooks(expression);
      continue;
    }
    const isLabel = name === 'initial' || name === 'animate' || name === 'exit';
    if (isLabel) {
      const isText = initializer !== undefined && ts.isStringLiteral(initializer);
      if (isText) {
        spec[name] = initializer.text;
      }
      continue;
    }
    const isNamedTransition = name === 'transition' && expression !== undefined && ts.isIdentifier(expression);
    if (isNamedTransition) {
      spec.transition = expression.text;
    }
  }
  if (!takesModuleLooks) {
    return null;
  }
  const hasLabels = spec.initial !== null && spec.animate !== null && spec.exit !== null;
  if (!hasLabels) {
    skip('motion element without initial, animate and exit');
  }
  return spec;
}

function nullGuardedType(statement, parameter) {
  const inner = nullableInner(parameter.type);
  if (inner === null) {
    return null;
  }
  const first = statement.body?.statements[0];
  const isIf = first !== undefined && ts.isIfStatement(first) && first.elseStatement === undefined;
  if (!isIf) {
    return null;
  }
  const test = unwrap(first.expression);
  const isStrictNull =
    ts.isBinaryExpression(test) &&
    test.operatorToken.kind === K.EqualsEqualsEqualsToken &&
    ts.isIdentifier(test.left) &&
    test.left.text === parameter.name.text &&
    test.right.kind === K.NullKeyword;
  if (!isStrictNull) {
    return null;
  }
  let returned = first.thenStatement;
  const isBlock = ts.isBlock(returned);
  if (isBlock) {
    const isOne = returned.statements.length === 1;
    if (!isOne) {
      return null;
    }
    returned = returned.statements[0];
  }
  const returnsNothing = ts.isReturnStatement(returned) && returned.expression === undefined;
  if (!returnsNothing) {
    return null;
  }
  return inner;
}

function nullableInner(node) {
  if (node === undefined) {
    return null;
  }
  if (!ts.isUnionTypeNode(node)) {
    return null;
  }
  if (node.types.length !== 2) {
    return null;
  }
  const [first, second] = node.types;
  const isNull = ts.isLiteralTypeNode(second) && second.literal.kind === K.NullKeyword;
  if (!isNull) {
    return null;
  }
  return first;
}

function optionalInner(node) {
  const isPair = node !== undefined && ts.isUnionTypeNode(node) && node.types.length === 2;
  if (!isPair) {
    return null;
  }
  const [first, second] = node.types;
  const isUndefined = second.kind === K.UndefinedKeyword;
  const isNull = ts.isLiteralTypeNode(second) && second.literal.kind === K.NullKeyword;
  const isMissing = isUndefined || isNull;
  if (!isMissing) {
    return null;
  }
  return first;
}

function isReadableNode(node) {
  if (ts.isIdentifier(node)) {
    return true;
  }
  if (!ts.isPropertyAccessExpression(node)) {
    return false;
  }
  return isReadableNode(unwrap(node.expression));
}

function isAbsentLiteral(node) {
  const inner = unwrap(node);
  if (isNullLiteral(inner)) {
    return true;
  }
  return ts.isIdentifier(inner) && inner.text === 'undefined';
}

const ABSENCE_OPERATORS = new Map([
  [K.EqualsEqualsEqualsToken, false],
  [K.EqualsEqualsToken, false],
  [K.ExclamationEqualsEqualsToken, true],
  [K.ExclamationEqualsToken, true],
]);

function absenceTestOf(node) {
  if (!ts.isBinaryExpression(node)) {
    return null;
  }
  const isPresent = ABSENCE_OPERATORS.get(node.operatorToken.kind);
  if (isPresent === undefined) {
    return null;
  }
  if (isAbsentLiteral(node.right)) {
    return { node: unwrap(node.left), isPresent };
  }
  if (isAbsentLiteral(node.left)) {
    return { node: unwrap(node.right), isPresent };
  }
  return null;
}

function isNullLiteral(node) {
  return node.kind === K.NullKeyword;
}

function declaredOrCastType(declaration) {
  if (declaration.type !== undefined) {
    return declaration.type;
  }
  let current = declaration.initializer;
  while (current !== undefined && ts.isParenthesizedExpression(current)) {
    current = current.expression;
  }
  const isCast = current !== undefined && ts.isAsExpression(current);
  if (!isCast) {
    return undefined;
  }
  return current.type;
}

function isStyleType(typeNode) {
  if (typeNode === undefined) {
    return false;
  }
  const isReference = ts.isTypeReferenceNode(typeNode);
  if (!isReference) {
    return false;
  }
  const typeName = typeNode.typeName;
  if (ts.isIdentifier(typeName)) {
    return typeName.text === 'CSSProperties';
  }
  const isReactMember = ts.isIdentifier(typeName.left) && typeName.left.text === 'React';
  return isReactMember && typeName.right.text === 'CSSProperties';
}

function literalStyleDeclaration(key, valueNode) {
  const cssName = cssProperty(key);
  if (ts.isStringLiteral(valueNode)) {
    return `${cssName}:${valueNode.text}`;
  }
  if (!ts.isNumericLiteral(valueNode)) {
    return null;
  }
  const number = Number(valueNode.text);
  let unit = '';
  const isZero = number === 0;
  const takesUnit = takesPixels(key) && !isZero;
  if (takesUnit) {
    unit = 'px';
  }
  return `${cssName}:${number}${unit}`;
}

function unwrap(node) {
  let current = node;
  for (;;) {
    const isWrapper =
      ts.isParenthesizedExpression(current) ||
      ts.isAsExpression(current) ||
      ts.isSatisfiesExpression(current) ||
      ts.isNonNullExpression(current) ||
      ts.isTypeAssertionExpression(current);
    if (!isWrapper) {
      return current;
    }
    current = current.expression;
  }
}

function isJsx(node) {
  const inner = unwrap(node);
  return ts.isJsxElement(inner) || ts.isJsxSelfClosingElement(inner) || ts.isJsxFragment(inner);
}

function returnsJsx(body) {
  let found = false;
  function visit(node) {
    if (found) {
      return;
    }
    const isNestedFunction =
      ts.isFunctionDeclaration(node) || ts.isFunctionExpression(node) || ts.isArrowFunction(node);
    if (isNestedFunction && node !== body) {
      return;
    }
    if (ts.isReturnStatement(node) && node.expression !== undefined && isJsx(node.expression)) {
      found = true;
      return;
    }
    ts.forEachChild(node, visit);
  }
  ts.forEachChild(body, visit);
  return found;
}

const NUMBER_TYPES = new Set(['i32', 'f64', 'usize']);
const UNSIGNED_TYPES = new Set(['usize', 'u32', 'u64']);
function returnStructNameOf(node, rust) {
  const name = node.name?.text ?? rust;
  const stem = name.replace(/Of$/, '');
  return pascal(stem);
}

const MATH_ROUNDINGS = new Set(['ceil', 'floor', 'round', 'abs']);

function derivedSignal(code) {
  const called = /^([a-z_][a-z0-9_]*)\(\)$/.exec(code);
  if (called !== null) {
    return `Signal::derive(${called[1]})`;
  }
  return `Signal::derive(move || ${code})`;
}

function isWholeNumber(item) {
  const isInteger = item.type === 'i32';
  const isRoundedFloat = item.type === 'f64' && item.isWhole === true;
  return isInteger || isRoundedFloat;
}

function isWholeLiteral(item) {
  const isWhole = item.type === 'i32';
  return isWhole && /^\d+$/.test(item.code);
}
const TEXT_TYPES = new Set(['str', 'String']);

function isNumber(type) {
  return NUMBER_TYPES.has(type);
}

function isReactNode(typeNode) {
  const isReference = typeNode !== undefined && ts.isTypeReferenceNode(typeNode);
  if (!isReference) {
    return false;
  }
  const name = typeNode.typeName.getText();
  return name === 'ReactNode' || name === 'React.ReactNode';
}

function isText(type) {
  return TEXT_TYPES.has(type);
}

function lazyArgumentOf(entry) {
  if (entry.isCaptured === true) {
    return entry.argument;
  }
  return `${entry.rust}.get_value()`;
}

function calleeNameOf(node) {
  if (node === undefined) {
    return null;
  }
  const inner = unwrap(node);
  const isCall = ts.isCallExpression(inner) && ts.isIdentifier(inner.expression);
  if (!isCall) {
    return null;
  }
  return inner.expression.text;
}

function returnedTextsOf(node) {
  const texts = [];
  let isPlain = true;
  const visit = (child) => {
    const isNested = ts.isFunctionLike(child) && child !== node;
    if (isNested) {
      return;
    }
    if (ts.isReturnStatement(child)) {
      const isText = child.expression !== undefined && ts.isStringLiteral(unwrap(child.expression));
      if (isText) {
        texts.push(unwrap(child.expression).text);
      } else {
        isPlain = false;
      }
    }
    ts.forEachChild(child, visit);
  };
  visit(node);
  const hasTexts = texts.length > 0;
  if (!isPlain || !hasTexts) {
    return null;
  }
  return texts;
}

const ROW_SEARCHES = new Set(['find', 'some', 'findIndex']);

function positionOf(iterator, closure, reads) {
  const code = `${iterator}.position(${closure}).map_or(-1, |index| index as i32)`;
  const found = value(code, 'i32', 9, reads);
  found.isPosition = true;
  return found;
}

function mentionsName(node, name) {
  if (ts.isIdentifier(node)) {
    return node.text === name;
  }
  let found = false;
  ts.forEachChild(node, (child) => {
    if (mentionsName(child, name)) {
      found = true;
    }
  });
  return found;
}

function searchedValueOf(body, name) {
  const test = unwrap(body);
  const isEquality = ts.isBinaryExpression(test) && test.operatorToken.kind === K.EqualsEqualsEqualsToken;
  if (!isEquality) {
    return null;
  }
  const left = unwrap(test.left);
  const right = unwrap(test.right);
  const isLeftParameter = ts.isIdentifier(left) && left.text === name;
  const isRightParameter = ts.isIdentifier(right) && right.text === name;
  if (isLeftParameter && !mentionsName(right, name)) {
    return right;
  }
  if (isRightParameter && !mentionsName(left, name)) {
    return left;
  }
  return null;
}

function isCopyType(type) {
  const isStaticText = type === 'str';
  const isFlag = type === 'bool';
  const isEnum = type.startsWith('enum:');
  return isStaticText || isFlag || isNumber(type) || isEnum;
}

function dioxusChildValue(code, type) {
  if (!isNumber(type)) {
    return `{${code}}`;
  }
  const fitsFormatString = !/["{}]/.test(code);
  if (fitsFormatString) {
    return `"{${code}}"`;
  }
  return `{${code}.to_string()}`;
}

function constType(type) {
  if (type === 'str') {
    return '&str';
  }
  if (type.startsWith('option:')) {
    return `Option<${constType(type.slice('option:'.length))}>`;
  }
  if (type.startsWith('array:')) {
    return `&[${constType(type.slice('array:'.length))}]`;
  }
  return rustType(type);
}

function rustType(type) {
  if (type === 'str') {
    return "&'static str";
  }
  if (type.startsWith('enum:')) {
    return type.slice('enum:'.length);
  }
  if (type === 'style') {
    return 'String';
  }
  if (type.startsWith('struct:')) {
    return type.slice('struct:'.length);
  }
  if (type.startsWith('array:')) {
    return `&'static [${rustType(type.slice('array:'.length))}]`;
  }
  if (type.startsWith('option:')) {
    return `Option<${rustType(type.slice('option:'.length))}>`;
  }
  if (type.startsWith('vec:')) {
    return `Vec<${rustType(type.slice('vec:'.length))}>`;
  }
  return rustTypeOf(type);
}

function collapsedIf(conditionCode, inner) {
  const last = inner.length - 1;
  const opensInner = last > 0 && inner[0].startsWith('    if ');
  const closesInner = last > 0 && inner[last] === '    }';
  const hasOr = conditionCode.includes('||');
  const body = inner.slice(1, last);
  const isOwnLevel = (line) => /^ {4}\S/.test(line);
  const holdsMore = body.some(isOwnLevel);
  const isAlone = opensInner && closesInner && !holdsMore;
  if (!isAlone || hasOr) {
    return null;
  }
  const innerHead = inner[0].trim().slice('if '.length);
  const bodyLines = body.map((line) => line.slice(4));
  return [`if ${conditionCode} && ${innerHead}`, ...bodyLines, '}'];
}

function isBlankText(child) {
  if (!ts.isJsxText(child)) {
    return false;
  }
  return jsxText(child.text) === '';
}

function signalOf(item) {
  const derivedCall = /^([a-z_][a-z0-9_]*)\(\)$/.exec(item.code);
  const followsState = item.reads.length > 0;
  const isDerived = derivedCall !== null && followsState;
  if (isDerived) {
    return `Signal::derive(${derivedCall[1]})`;
  }
  return `Signal::derive(move || ${item.code})`;
}

function motionTypeOf(name) {
  if (name === 'Variants') {
    return 'PresenceMotion';
  }
  return name;
}

const SVG_CHILD_TAGS = new Set([
  'circle', 'ellipse', 'line', 'path', 'polygon', 'polyline', 'rect', 'g', 'defs', 'linearGradient',
  'radialGradient', 'stop', 'clipPath', 'mask',
]);

function readsName(code, name) {
  const pattern = new RegExp(`(^|[^A-Za-z0-9_.])${name}($|[^A-Za-z0-9_])`);
  return pattern.test(code);
}

function isRelativePath(path) {
  const isChild = path.startsWith('self::');
  const isSibling = path.startsWith('super::');
  return isChild || isSibling;
}

function variantIsBuilt(text, name, variant) {
  const pattern = new RegExp(`\\b${name}::${variant}\\b(?!\\s*(=>|\\|))`);
  return pattern.test(text);
}

function isIndexArrow(node) {
  const isArrow = node !== undefined && ts.isArrowFunction(node);
  const hasTwoParameters = isArrow && node.parameters.length === 2;
  if (!hasTwoParameters) {
    return false;
  }
  const second = node.parameters[1].name;
  const body = unwrap(node.body);
  const isNamed = ts.isIdentifier(second) && ts.isIdentifier(body);
  if (!isNamed) {
    return false;
  }
  return second.text === body.text;
}

function isNumberListType(node) {
  const isList = node !== undefined && ts.isArrayTypeNode(node);
  if (!isList) {
    return false;
  }
  return node.elementType.kind === K.NumberKeyword;
}

function isReadonlyType(node) {
  const isOperator = ts.isTypeOperatorNode(node);
  return isOperator && node.operator === K.ReadonlyKeyword;
}

function isMarkedTupleMember(element) {
  const isNamed = ts.isNamedTupleMember(element);
  const isOptional = ts.isOptionalTypeNode(element);
  const isRest = ts.isRestTypeNode(element);
  return isNamed || isOptional || isRest;
}

function isEntryOf(node, key) {
  const isNamedEntry = ts.isPropertyAssignment(node) && ts.isIdentifier(node.name);
  return isNamedEntry && node.name.text === key;
}

function isCountLiteral(element) {
  if (!ts.isNumericLiteral(element)) {
    return false;
  }
  return /^[0-9]+$/.test(element.text);
}

function attributeReads(attribute, key) {
  const initializer = attribute.initializer;
  const isExpression = initializer !== undefined && ts.isJsxExpression(initializer);
  if (!isExpression) {
    return false;
  }
  const inner = unwrap(initializer.expression);
  if (ts.isIdentifier(inner)) {
    return inner.text === key;
  }
  if (ts.isPropertyAccessExpression(inner)) {
    return inner.name.text === key;
  }
  return false;
}

const SCALAR_CONSTANT_TYPES = new Set(['str', 'i32', 'f64', 'bool', 'u64', 'usize']);

function textPatternBinding(target, context) {
  if (!ts.isIdentifier(target)) {
    return null;
  }
  const binding = context.scope.get(target.text);
  const isPattern = binding !== undefined && binding.kind === 'text-pattern';
  if (!isPattern) {
    return null;
  }
  return binding;
}

function splitSeparator(separator) {
  const isPlainCharacter = separator.length === 1 && separator !== "'" && separator !== '\\';
  if (isPlainCharacter) {
    return `'${separator}'`;
  }
  return rustString(separator);
}

function visibilityOf(isPublic) {
  if (isPublic) {
    return 'pub ';
  }
  return '';
}

function recordShapeOf(typeNode, source) {
  const recordNode = partialInner(typeNode, source);
  const isPartial = recordNode !== typeNode;
  const isRecord = isGenericNamed(recordNode, 'Record', source);
  if (!isRecord) {
    return null;
  }
  const [keyNode, valueNode] = recordNode.typeArguments ?? [];
  const isExcluding = isGenericNamed(keyNode, 'Exclude', source);
  if (isExcluding) {
    const [enumNode] = keyNode.typeArguments ?? [];
    return { keyNode: enumNode, valueNode, isPartial: true };
  }
  return { keyNode, valueNode, isPartial };
}

function partialInner(typeNode, source) {
  const isPartial = isGenericNamed(typeNode, 'Partial', source);
  if (!isPartial) {
    return typeNode;
  }
  const [inner] = typeNode.typeArguments ?? [];
  if (inner === undefined) {
    return typeNode;
  }
  return inner;
}

function isGenericNamed(typeNode, name, source) {
  const isReference = typeNode !== undefined && ts.isTypeReferenceNode(typeNode);
  if (!isReference) {
    return false;
  }
  return typeNode.typeName.getText(source) === name;
}

function recordReturnTypeOf(record) {
  const entryType = recordEntryTypeOf(record);
  if (record.isOptional === true) {
    return `Option<${entryType}>`;
  }
  return entryType;
}

function recordEntryOf(record) {
  const holdsValues = record.valueType !== undefined;
  if (holdsValues) {
    const isList = record.valueType.startsWith('array:');
    return { type: record.valueType, isRef: isList };
  }
  const holdsTexts = record.structName === null;
  if (holdsTexts) {
    return { type: 'str', isRef: false };
  }
  return { type: `struct:${record.structName}`, isRef: true };
}

function recordEntryTypeOf(record) {
  const holdsIcons = record.valueType === 'Icon';
  if (holdsIcons) {
    return 'Icon';
  }
  const holdsValues = record.valueType !== undefined;
  if (holdsValues) {
    return rustType(record.valueType);
  }
  const holdsTexts = record.structName === null;
  if (holdsTexts) {
    return "&'static str";
  }
  return `&'static ${record.structName}`;
}

function unionTagOf(members) {
  const areObjects = members.every((member) => ts.isTypeLiteralNode(member));
  if (!areObjects) {
    return null;
  }
  const [first] = members;
  for (const property of first.members) {
    const hasName = ts.isPropertySignature(property) && ts.isIdentifier(property.name);
    if (!hasName) {
      continue;
    }
    const key = property.name.text;
    const values = members.map((member) => tagTextOf(member, key));
    const isTag = values.every((text) => text !== null);
    if (!isTag) {
      continue;
    }
    const distinct = new Set(values);
    const isDistinct = distinct.size === values.length;
    if (isDistinct) {
      return { key, values };
    }
  }
  return null;
}

function tagTextOf(member, key) {
  for (const property of member.members) {
    const isNamed = ts.isPropertySignature(property) && ts.isIdentifier(property.name) && property.name.text === key;
    if (!isNamed) {
      continue;
    }
    const type = property.type;
    const isLiteral = type !== undefined && ts.isLiteralTypeNode(type) && ts.isStringLiteral(type.literal);
    if (!isLiteral) {
      return null;
    }
    return type.literal.text;
  }
  return null;
}

function isSharedFieldType(type) {
  const isPlain = ['str', 'i32', 'f64', 'usize', 'bool'].includes(type);
  const isEnum = type.startsWith('enum:');
  return isPlain || isEnum;
}

function recordValueOf(record, code) {
  const holdsValues = record.valueType !== undefined;
  if (holdsValues) {
    return code;
  }
  const holdsTexts = record.structName === null;
  if (holdsTexts) {
    return code;
  }
  return `&${code}`;
}

const NUMBER_LOCALES = { en: 'En', 'en-US': 'EnUs', 'en-IE': 'EnIe' };

const FIELD_OPEN = '\u0001';
const FIELD_KEY = '\u0003';
const FIELD_TEXT = '\u0002';
const FIELD_CLOSE = '\u0004';
const FIELD_INIT_PATTERN = /\u0001([^\u0003]*)\u0003([^\u0002]*)\u0002([^\u0001\u0004]*)\u0004(, )?/g;

const COMPOUND_ASSIGNMENTS = {
  [K.PlusEqualsToken]: '+=',
  [K.MinusEqualsToken]: '-=',
  [K.AsteriskEqualsToken]: '*=',
};

const NUMBER_FORMAT_CHOICES = {
  notation: { field: 'notation', variants: { standard: 'Notation::Standard', compact: 'Notation::Compact' } },
  signDisplay: {
    field: 'sign_display',
    variants: {
      auto: 'SignDisplay::Auto',
      always: 'SignDisplay::Always',
      exceptZero: 'SignDisplay::ExceptZero',
      negative: 'SignDisplay::Negative',
      never: 'SignDisplay::Never',
    },
  },
  currencySign: {
    field: 'currency_sign',
    variants: { standard: 'CurrencySign::Standard', accounting: 'CurrencySign::Accounting' },
  },
};

const NUMBER_FORMAT_DIGITS = {
  minimumIntegerDigits: 'minimum_integer_digits',
  minimumFractionDigits: 'minimum_fraction_digits',
  maximumFractionDigits: 'maximum_fraction_digits',
};

const NUMBER_UNITS = { gigabyte: 'Gigabyte', percent: 'Percent' };

const NUMBER_FORMAT_KEYS = new Set([
  'style',
  'currency',
  'unit',
  'useGrouping',
  ...Object.keys(NUMBER_FORMAT_CHOICES),
  ...Object.keys(NUMBER_FORMAT_DIGITS),
]);

function isUntypedNumberFormatOptions(node) {
  const isObject = node !== undefined && ts.isObjectLiteralExpression(node);
  if (!isObject) {
    return false;
  }
  let hasStyle = false;
  let hasDigits = false;
  for (const property of node.properties) {
    const isAssignment = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
    if (!isAssignment) {
      return false;
    }
    const key = property.name.text;
    if (!NUMBER_FORMAT_KEYS.has(key)) {
      return false;
    }
    if (key === 'style') {
      hasStyle = true;
    }
    const isDigits = key === 'minimumFractionDigits' || key === 'maximumFractionDigits';
    if (isDigits) {
      hasDigits = true;
    }
  }
  return hasStyle || hasDigits;
}

const GROUPINGS = { auto: 'Grouping::Auto', always: 'Grouping::Always', min2: 'Grouping::Min2' };

function enumsOfField(field) {
  const names = [];
  for (const match of field.matchAll(/\b([A-Z][A-Za-z]*)::/g)) {
    names.push(match[1]);
  }
  return names;
}

function numberFormatHelper(binding) {
  const lines = [`fn ${binding.rust}(value: f64) -> String {`];
  const hasFields = binding.fields.length > 0;
  const hasConstant = binding.options !== null;
  if (hasConstant) {
    lines.push(`    let options = ${binding.options.rust};`);
  } else if (hasFields) {
    lines.push('    let options = NumberFormatOptions {');
    for (const field of binding.fields) {
      lines.push(`        ${field}`);
    }
    lines.push('        ..NumberFormatOptions::new()');
    lines.push('    };');
  } else {
    lines.push('    let options = NumberFormatOptions::new();');
  }
  lines.push(`    let format = NumberFormat::new(NumberLocale::${binding.locale}, &options);`);
  lines.push('    let Ok(format) = format else {');
  lines.push('        return value.to_string();');
  lines.push('    };');
  lines.push('    format.format(value)');
  lines.push('}');
  return lines.join('\n');
}

function numberFormatOptionsConstant(binding) {
  const lines = [`const ${binding.rust}: NumberFormatOptions = NumberFormatOptions {`];
  for (const field of binding.fields) {
    lines.push(`    ${field}`);
  }
  lines.push('    ..NumberFormatOptions::new()');
  lines.push('};');
  return lines.join('\n');
}

function isNumberFormatOptionsType(typeNode) {
  const isReference = typeNode !== undefined && ts.isTypeReferenceNode(typeNode);
  if (!isReference) {
    return false;
  }
  const typeName = typeNode.typeName;
  if (!ts.isQualifiedName(typeName)) {
    return false;
  }
  const isIntl = ts.isIdentifier(typeName.left) && typeName.left.text === 'Intl';
  const isOptions = typeName.right.text === 'NumberFormatOptions';
  return isIntl && isOptions;
}

const NUMBER_CURRENCIES = { USD: 'Usd', EUR: 'Eur' };

const LOCALE_TEXT_HELPER = `fn locale_text(value: f64, locale: NumberLocale) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(locale, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}`;

const ICON_NUMBER_PROPS = { size: 'size', strokeWidth: 'stroke_width' };

const CASE_METHODS = { toUpperCase: 'to_uppercase', toLowerCase: 'to_lowercase' };

const PRECEDENCE = { '||': 1, '&&': 2, '==': 3, '!=': 3, '<': 3, '>': 3, '<=': 3, '>=': 3, '+': 4, '-': 4, '*': 5, '/': 5, '%': 5 };
const OPERATORS = {
  [K.EqualsEqualsEqualsToken]: '==',
  [K.EqualsEqualsToken]: '==',
  [K.ExclamationEqualsEqualsToken]: '!=',
  [K.ExclamationEqualsToken]: '!=',
  [K.LessThanToken]: '<',
  [K.GreaterThanToken]: '>',
  [K.LessThanEqualsToken]: '<=',
  [K.GreaterThanEqualsToken]: '>=',
  [K.PlusToken]: '+',
  [K.MinusToken]: '-',
  [K.AsteriskToken]: '*',
  [K.SlashToken]: '/',
  [K.PercentToken]: '%',
  [K.AmpersandAmpersandToken]: '&&',
  [K.BarBarToken]: '||',
};

function topStatementOf(node) {
  let statement = node;
  while (!ts.isSourceFile(statement.parent)) {
    statement = statement.parent;
  }
  return statement;
}

function value(code, type, precedence = 9, reads = []) {
  return { code, type, precedence, reads };
}

function readsOf(...values) {
  const reads = new Set();
  for (const item of values) {
    for (const read of item.reads) {
      reads.add(read);
    }
  }
  return [...reads];
}

class Scope {
  constructor(parent = null) {
    this.parent = parent;
    this.names = new Map();
  }

  get(name) {
    if (this.names.has(name)) {
      return this.names.get(name);
    }
    if (this.parent === null) {
      return undefined;
    }
    return this.parent.get(name);
  }

  set(name, binding) {
    this.names.set(name, binding);
  }

  hasRust(rust) {
    for (const binding of this.names.values()) {
      const isWritten = binding?.rust === rust;
      if (isWritten) {
        return true;
      }
    }
    if (this.parent === null) {
      return false;
    }
    return this.parent.hasRust(rust);
  }
}

class Frame {
  constructor(taken = new Set()) {
    this.lines = [];
    this.taken = new Set(taken);
  }

  name(given) {
    let base = given;
    const isKeyword = ident(given) !== given;
    if (isKeyword) {
      base = `${given}_value`;
    }
    let candidate = base;
    let index = 2;
    while (this.taken.has(candidate)) {
      candidate = `${base}_${index}`;
      index += 1;
    }
    this.taken.add(candidate);
    return candidate;
  }

  hoist(base, code) {
    const name = this.name(base);
    this.lines.push(`let ${name} = ${code};`);
    return name;
  }
}

function refUses(node, name) {
  const uses = [];
  const visit = (child) => {
    const isUse = ts.isIdentifier(child) && child.text === name;
    const isDeclaration = isUse && ts.isVariableDeclaration(child.parent) && child.parent.name === child;
    if (isUse && !isDeclaration) {
      uses.push(child);
    }
    ts.forEachChild(child, visit);
  };
  ts.forEachChild(node, visit);
  return uses;
}

const DIGIT_OPTIONS = {
  minimumIntegerDigits: 'minimum_integer_digits',
  minimumFractionDigits: 'minimum_fraction_digits',
  maximumFractionDigits: 'maximum_fraction_digits',
};

const AUTOPLAY_SIGNALS = { isAutoplaying: 'is_autoplaying', isInView: 'is_in_view' };

function autoplayStepFields(element) {
  const node = unwrap(element);
  const isObject = node !== undefined && ts.isObjectLiteralExpression(node);
  if (!isObject) {
    return null;
  }
  const fields = {};
  for (const property of node.properties) {
    const isAssignment = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
    if (!isAssignment) {
      return null;
    }
    fields[property.name.text] = property.initializer;
  }
  const names = Object.keys(fields).sort().join(',');
  if (names !== 'after,run') {
    return null;
  }
  return fields;
}

function mappedAutoplayStep(node) {
  if (node === undefined) {
    return null;
  }
  const call = unwrap(node);
  const isCall = ts.isCallExpression(call) && ts.isPropertyAccessExpression(call.expression);
  if (!isCall) {
    return null;
  }
  const method = call.expression.name.text;
  const isMapping = method === 'map' || method === 'flatMap';
  const hasOneArgument = call.arguments.length === 1;
  if (!isMapping || !hasOneArgument) {
    return null;
  }
  const arrow = unwrap(call.arguments[0]);
  if (!ts.isArrowFunction(arrow)) {
    return null;
  }
  const parameters = arrow.parameters;
  const hasNoParameter = parameters.length === 0;
  const areNamed = parameters.every((entry) => ts.isIdentifier(entry.name));
  const hasNamedParameters = parameters.length <= 2 && areNamed;
  if (!hasNoParameter && !hasNamedParameters) {
    return null;
  }
  let parameter = null;
  if (parameters.length > 0) {
    parameter = parameters[0].name.text;
  }
  let indexParameter = null;
  if (parameters.length === 2) {
    indexParameter = parameters[1].name.text;
  }
  const isFlat = method === 'flatMap';
  let steps = [arrow.body];
  if (isFlat) {
    const body = unwrap(arrow.body);
    if (!ts.isArrayLiteralExpression(body)) {
      return null;
    }
    steps = [...body.elements];
  }
  const areSteps = steps.length > 0 && steps.every((step) => autoplayStepFields(step) !== null);
  if (!areSteps) {
    return null;
  }
  return { list: call.expression.expression, steps, parameter, indexParameter, isFlat };
}

function isAutoplayStepList(node) {
  const mapped = mappedAutoplayStep(node);
  if (mapped !== null) {
    return true;
  }
  const isList = node !== undefined && ts.isArrayLiteralExpression(node);
  if (!isList) {
    return false;
  }
  const hasSteps = node.elements.length > 0;
  if (!hasSteps) {
    return false;
  }
  return node.elements.every((element) => autoplayStepFields(element) !== null);
}

function namesHandler(node, scope) {
  if (node === undefined) {
    return false;
  }
  let found = false;
  const visit = (child) => {
    if (ts.isIdentifier(child)) {
      const binding = scope.get(child.text);
      const isHandler = binding !== undefined && binding.kind === 'handler';
      if (isHandler) {
        found = true;
      }
    }
    ts.forEachChild(child, visit);
  };
  visit(node);
  return found;
}

function isFocusRefUse(use) {
  const holder = use.parent;
  const isRefAttribute = ts.isJsxExpression(holder) && ts.isJsxAttribute(holder.parent) && holder.parent.name.getText() === 'ref';
  if (isRefAttribute) {
    return true;
  }
  const call = holder?.parent?.parent;
  const isCall = call !== undefined && ts.isCallExpression(call);
  if (!isCall) {
    return false;
  }
  return focusTarget(call) === use.text;
}

function focusTarget(call) {
  const callee = call.expression;
  const isMethod = ts.isPropertyAccessExpression(callee) && callee.name.text === 'focus';
  if (!isMethod) {
    return null;
  }
  const holder = callee.expression;
  const isCurrent = ts.isPropertyAccessExpression(holder) && holder.name.text === 'current';
  if (!isCurrent) {
    return null;
  }
  const hasArguments = call.arguments.length > 0;
  const isName = ts.isIdentifier(holder.expression);
  if (hasArguments || !isName) {
    return null;
  }
  return holder.expression.text;
}

const FLAVOUR_TEXTS = {
  leptos: {
    crateName: 'ndekoui_leptos',
    framework: 'use leptos::prelude::*;',
    returnType: 'impl IntoView',
    recordViewType: 'AnyView',
  },
  dioxus: {
    crateName: 'ndekoui_dioxus',
    framework: 'use dioxus::prelude::*;',
    returnType: 'Element',
    recordViewType: 'Element',
  },
};

function statementsOf(body) {
  if (ts.isBlock(body)) {
    return body.statements;
  }
  const statement = ts.factory.createExpressionStatement(body);
  return [statement];
}

function optionalFlagText(item) {
  const code = `${item.code}.map(|flag| flag.to_string())`;
  return value(code, 'option:String', 9, item.reads);
}

function isSetterHandedToEvent(node, name) {
  const isAttribute = ts.isJsxAttribute(node) && node.initializer !== undefined;
  if (!isAttribute) {
    return false;
  }
  const holder = node.initializer;
  const holdsExpression = ts.isJsxExpression(holder) && holder.expression !== undefined;
  if (!holdsExpression) {
    return false;
  }
  const expression = holder.expression;
  const isName = ts.isIdentifier(expression) && expression.text === name;
  return isName;
}

const TEXT_PATTERNS = { '/^[^\\s@]+@[^\\s@]+\\.[^\\s@]+$/': 'is_email_shaped' };

const TEXT_TESTS = { startsWith: 'starts_with', endsWith: 'ends_with', includes: 'contains' };

const MOUSE_EVENT = 'mouse-event';
const POINTER_EVENT = 'pointer-event';
const KEYBOARD_EVENT = 'keyboard-event';
const SUBMIT_EVENT = 'submit-event';

const DOM_TEXT_TYPES = new Set(['ScrollBehavior']);

function windowScrollOptions(call) {
  const callee = call.expression;
  const isMember = ts.isPropertyAccessExpression(callee) && ts.isIdentifier(callee.expression);
  if (!isMember) {
    return null;
  }
  const isWindow = callee.expression.text === 'window';
  const isScrollTo = callee.name.text === 'scrollTo';
  const isWindowScroll = isWindow && isScrollTo;
  if (!isWindowScroll) {
    return null;
  }
  const [options] = call.arguments;
  const hasOneObject = call.arguments.length === 1 && ts.isObjectLiteralExpression(unwrap(options));
  if (!hasOneObject) {
    skip('window.scrollTo with something else than one options object');
  }
  return unwrap(options);
}

const ARITHMETIC_OPERATORS = {
  [K.PlusToken]: '+',
  [K.MinusToken]: '-',
  [K.AsteriskToken]: '*',
  [K.SlashToken]: '/',
};

function workedOutNumber(left, operator, right) {
  const isEitherUnknown = left === undefined || right === undefined;
  if (isEitherUnknown) {
    return undefined;
  }
  if (operator === '+') {
    return left + right;
  }
  if (operator === '-') {
    return left - right;
  }
  if (operator === '*') {
    return left * right;
  }
  return left / right;
}

function constantOperand(term, type) {
  if (term.type === type) {
    return term.code;
  }
  const isWholeLiteral = term.isLiteral === true && term.type === 'i32';
  const isFloatTarget = type === 'f64';
  if (isWholeLiteral && isFloatTarget) {
    return `${term.code}.0`;
  }
  if (isWholeLiteral) {
    return term.code;
  }
  let code = term.code;
  const needsParentheses = term.precedence < 9;
  if (needsParentheses) {
    code = `(${code})`;
  }
  return `${code} as ${rustType(type)}`;
}

function lengthAsNumber(item) {
  const isCall = item.precedence >= 9;
  let code = item.code;
  if (!isCall) {
    code = `(${code})`;
  }
  const cast = value(`${code} as i32`, 'i32', 7, item.reads);
  cast.isCast = true;
  return cast;
}

function numberOfLength(item) {
  if (item.type === 'usize') {
    return lengthAsNumber(item);
  }
  return item;
}

function iconReadsState(props) {
  for (const prop of props) {
    const items = [prop.value, prop.expr, prop.flag, prop.boolText, prop.optionalBoolText, prop.optionalText];
    for (const item of items) {
      const reads = item?.reads ?? [];
      if (reads.length > 0) {
        return true;
      }
    }
  }
  return false;
}

function byFirst(first, second) {
  if (first[0] < second[0]) {
    return -1;
  }
  if (first[0] > second[0]) {
    return 1;
  }
  return 0;
}

function docLines(text) {
  const lines = commentLines('///', text);
  return `${lines.join('\n')}\n`;
}

function attributesText(attrs) {
  if (attrs.length === 0) {
    return '';
  }
  return ` ${attrs.join(' ')}`;
}

function padded(line, pad) {
  if (line === '') {
    return line;
  }
  return `${pad}${line}`;
}

function structNameOf(type) {
  const match = /^(?:option:)?(?:array:)?struct:([A-Za-z0-9_]+)$/.exec(type);
  if (match === null) {
    return null;
  }
  return match[1];
}

function identityEquality(name) {
  const lines = [
    `impl PartialEq for ${name} {`,
    '    fn eq(&self, other: &Self) -> bool {',
    '        std::ptr::eq(self, other)',
    '    }',
    '}',
  ];
  return lines.join('\n');
}

function booleanText(node) {
  if (node.kind === K.TrueKeyword) {
    return 'true';
  }
  return 'false';
}

function argumentsText(args) {
  if (args.length === 0) {
    return '';
  }
  return `, ${args.join(', ')}`;
}

function formatParts(code) {
  const start = /^format!\("/.exec(code);
  const ends = code.endsWith(')');
  if (start === null || !ends) {
    return null;
  }
  let index = start[0].length;
  while (index < code.length && code[index] !== '"') {
    if (code[index] === '\\') {
      index += 1;
    }
    index += 1;
  }
  const format = code.slice(start[0].length, index);
  const rest = code.slice(index + 1, -1);
  const args = [];
  if (rest === '') {
    return { format, args };
  }
  if (!rest.startsWith(', ')) {
    return null;
  }
  let depth = 0;
  let isQuoted = false;
  let current = '';
  for (let position = 2; position < rest.length; position++) {
    const character = rest[position];
    const isEscape = isQuoted && character === '\\';
    if (isEscape) {
      current += character + rest[position + 1];
      position += 1;
      continue;
    }
    if (character === '"') {
      isQuoted = !isQuoted;
    }
    const isOpen = !isQuoted && '([{'.includes(character);
    const isClose = !isQuoted && ')]}'.includes(character);
    if (isOpen) {
      depth += 1;
    }
    if (isClose) {
      depth -= 1;
    }
    const isSeparator = !isQuoted && depth === 0 && character === ',';
    if (isSeparator) {
      args.push(current.trim());
      current = '';
      continue;
    }
    current += character;
  }
  args.push(current.trim());
  return { format, args };
}

function timerKindOf(node, names) {
  if (!ts.isCallExpression(node)) {
    return null;
  }
  const callee = node.expression;
  let name = null;
  if (ts.isIdentifier(callee)) {
    name = callee.text;
  }
  const isWindowMethod =
    ts.isPropertyAccessExpression(callee) && ts.isIdentifier(callee.expression) && callee.expression.text === 'window';
  if (isWindowMethod) {
    name = callee.name.text;
  }
  const isKnown = name !== null && names.includes(name);
  if (!isKnown) {
    return null;
  }
  return name;
}

function textListStart(initial, typeArgument) {
  if (!ts.isArrayLiteralExpression(initial)) {
    return null;
  }
  const isEmpty = initial.elements.length === 0;
  if (isEmpty) {
    const isTextList = typeArgument !== undefined && isTextArrayType(typeArgument);
    if (!isTextList) {
      return null;
    }
    return 'Vec::new()';
  }
  const texts = [];
  for (const element of initial.elements) {
    if (!ts.isStringLiteral(element)) {
      return null;
    }
    texts.push(`${rustString(element.text)}.to_string()`);
  }
  return `vec![${texts.join(', ')}]`;
}

function isTextArrayType(typeNode) {
  const isArray = ts.isArrayTypeNode(typeNode);
  if (!isArray) {
    return false;
  }
  return typeNode.elementType.kind === K.StringKeyword;
}

function listUnionSourceOf(typeNode) {
  const isIndexed = ts.isIndexedAccessTypeNode(typeNode);
  if (!isIndexed) {
    return null;
  }
  const isNumberIndex = typeNode.indexType.kind === K.NumberKeyword;
  let object = typeNode.objectType;
  while (ts.isParenthesizedTypeNode(object)) {
    object = object.type;
  }
  const isTypeQuery = ts.isTypeQueryNode(object) && ts.isIdentifier(object.exprName);
  if (!isNumberIndex || !isTypeQuery) {
    return null;
  }
  return object.exprName.text;
}

function textListOfConstant(statements, name) {
  for (const statement of statements) {
    if (!ts.isVariableStatement(statement)) {
      continue;
    }
    for (const declaration of statement.declarationList.declarations) {
      const isNamed = ts.isIdentifier(declaration.name) && declaration.name.text === name;
      if (!isNamed || declaration.initializer === undefined) {
        continue;
      }
      const list = unwrap(declaration.initializer);
      if (!ts.isArrayLiteralExpression(list)) {
        return null;
      }
      const areTexts = list.elements.every((element) => ts.isStringLiteral(element));
      if (!areTexts) {
        return null;
      }
      return list.elements.map((element) => element.text);
    }
  }
  return null;
}

function isEnumHandler(handler) {
  const hasOneParam = handler.params.length === 1;
  if (!hasOneParam) {
    return false;
  }
  return handler.params[0].type.startsWith('enum:');
}

function isNumberHandler(handler) {
  const hasOneParam = handler.params.length === 1;
  if (!hasOneParam) {
    return false;
  }
  return NUMBER_TYPES.has(handler.params[0].type);
}

function delayedHandlerName(node) {
  const kind = timerKindOf(node, ['setTimeout']);
  if (kind === null) {
    return null;
  }
  const [callback] = node.arguments;
  const isName = callback !== undefined && ts.isIdentifier(callback);
  if (!isName) {
    return null;
  }
  return callback.text;
}

function directNames(body) {
  const names = new Set();
  const visit = (node) => {
    const isFunction = ts.isArrowFunction(node) || ts.isFunctionExpression(node) || ts.isFunctionDeclaration(node);
    if (isFunction) {
      return;
    }
    if (ts.isIdentifier(node)) {
      names.add(node.text);
    }
    ts.forEachChild(node, visit);
  };
  ts.forEachChild(body, visit);
  return names;
}

function closureCall(head, lines, tail) {
  const isOneLine = lines.length === 1;
  if (isOneLine) {
    const line = lines[0].trim().replace(/;$/, '');
    return [`${head}move || ${line}${tail}`];
  }
  const body = lines.map((line) => `    ${line}`);
  return [`${head}move || {`, ...body, `}${tail}`];
}

function glyphOf(statement) {
  if (statement.body === undefined) {
    return null;
  }
  const returned = [];
  const visit = (node) => {
    const isFunction = ts.isArrowFunction(node) || ts.isFunctionExpression(node) || ts.isFunctionDeclaration(node);
    if (isFunction) {
      return;
    }
    if (ts.isReturnStatement(node)) {
      returned.push(node.expression);
    }
    ts.forEachChild(node, visit);
  };
  ts.forEachChild(statement.body, visit);
  if (returned.length === 0) {
    return null;
  }
  const fields = new Map();
  for (const expression of returned) {
    const isBare = expression === undefined;
    if (isBare) {
      return null;
    }
    const object = unwrap(expression);
    const isObject = object !== undefined && ts.isObjectLiteralExpression(object);
    if (!isObject) {
      return null;
    }
    const entry = glyphEntryOf(object);
    if (entry === null) {
      return null;
    }
    for (const [field, node] of entry.views) {
      const drawn = fields.get(field) ?? [];
      drawn.push({ key: entry.key, node });
      fields.set(field, drawn);
    }
  }
  const hasViews = fields.size > 0;
  if (!hasViews) {
    return null;
  }
  return { fields, views: new Map() };
}

function glyphEntryOf(object) {
  let key = null;
  const views = [];
  for (const property of object.properties) {
    const isNamed = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
    if (!isNamed) {
      return null;
    }
    const name = property.name.text;
    const initializer = unwrap(property.initializer);
    const isKey = name === 'key';
    if (isKey) {
      const isText = ts.isStringLiteral(initializer) || ts.isNoSubstitutionTemplateLiteral(initializer);
      if (!isText) {
        return null;
      }
      key = initializer.text;
      continue;
    }
    if (!isJsx(initializer)) {
      return null;
    }
    views.push([name, initializer]);
  }
  if (key === null) {
    return null;
  }
  return { key, views };
}

function glyphKeyOf(expression, glyph) {
  const isGlyph = glyph !== undefined && glyph !== null;
  if (!isGlyph) {
    return null;
  }
  const object = unwrap(expression);
  const isObject = object !== undefined && ts.isObjectLiteralExpression(object);
  if (!isObject) {
    return null;
  }
  const entry = glyphEntryOf(object);
  if (entry === null) {
    return null;
  }
  return entry.key;
}

function labelViewsOf(expression, scope) {
  const call = unwrap(expression);
  const isMap =
    ts.isCallExpression(call) &&
    ts.isPropertyAccessExpression(call.expression) &&
    call.expression.name.text === 'map' &&
    ts.isIdentifier(call.expression.expression) &&
    call.arguments.length === 1;
  if (!isMap) {
    return null;
  }
  const callback = labelFunctionOf(call.arguments[0], scope);
  const isOneParameter = callback !== null && callback.parameters.length === 1 && ts.isIdentifier(callback.parameters[0].name);
  if (!isOneParameter) {
    return null;
  }
  const parameter = callback.parameters[0].name.text;
  const object = returnedObjectOf(callback.body);
  if (object === null) {
    return null;
  }
  let valueField = null;
  let label = null;
  for (const property of object.properties) {
    if (!ts.isPropertyAssignment(property)) {
      return null;
    }
    const key = property.name.text;
    const initializer = unwrap(property.initializer);
    const isRowField =
      ts.isPropertyAccessExpression(initializer) &&
      ts.isIdentifier(initializer.expression) &&
      initializer.expression.text === parameter;
    if (key === 'value' && isRowField) {
      valueField = initializer.name.text;
      continue;
    }
    if (key === 'label' && isJsx(initializer)) {
      label = initializer;
      continue;
    }
    return null;
  }
  const isLabelled = valueField !== null && label !== null;
  if (!isLabelled) {
    return null;
  }
  const rowsName = call.expression.expression.text;
  return { rowsName, parameter, valueField, label };
}

function callsEmptyTextFunction(node, scope) {
  const isCall = ts.isCallExpression(node) && ts.isIdentifier(node.expression);
  if (!isCall) {
    return false;
  }
  const binding = scope.get(node.expression.text);
  const isFunction = binding?.kind === 'fn' && binding.node?.body !== undefined;
  if (!isFunction) {
    return false;
  }
  return returnsEmptyText(binding.node.body);
}

function readsEmptyTextField(node, source) {
  if (!ts.isPropertyAccessExpression(node)) {
    return false;
  }
  const name = node.name.text;
  return setsEmptyTextField(source, name);
}

function setsEmptyTextField(node, name) {
  const isEmptyField =
    ts.isPropertyAssignment(node) &&
    ts.isIdentifier(node.name) &&
    node.name.text === name &&
    ts.isStringLiteralLike(node.initializer) &&
    node.initializer.text === '';
  if (isEmptyField) {
    return true;
  }
  let found = false;
  ts.forEachChild(node, (child) => {
    if (found) {
      return;
    }
    found = setsEmptyTextField(child, name);
  });
  return found;
}

function returnsEmptyText(node) {
  const isEmptyReturn =
    ts.isReturnStatement(node) &&
    node.expression !== undefined &&
    ts.isStringLiteralLike(node.expression) &&
    node.expression.text === '';
  if (isEmptyReturn) {
    return true;
  }
  const isInnerFunction = ts.isFunctionLike(node);
  if (isInnerFunction) {
    return false;
  }
  let found = false;
  ts.forEachChild(node, (child) => {
    if (found) {
      return;
    }
    found = returnsEmptyText(child);
  });
  return found;
}

function labelFunctionOf(argument, scope) {
  if (ts.isArrowFunction(argument)) {
    return argument;
  }
  if (!ts.isIdentifier(argument)) {
    return null;
  }
  const binding = scope.get(argument.text);
  const isFunction = binding?.kind === 'fn' && binding.node !== undefined && ts.isFunctionDeclaration(binding.node);
  if (!isFunction) {
    return null;
  }
  return binding.node;
}

function returnedObjectOf(body) {
  let returned = body;
  const isBlock = ts.isBlock(body);
  if (isBlock) {
    const [statement] = body.statements;
    const isOneReturn = body.statements.length === 1 && ts.isReturnStatement(statement) && statement.expression !== undefined;
    if (!isOneReturn) {
      return null;
    }
    returned = statement.expression;
  }
  const object = unwrap(returned);
  if (!ts.isObjectLiteralExpression(object)) {
    return null;
  }
  return object;
}

function joinedListsOf(expression) {
  const call = unwrap(expression);
  const isFlatMap =
    ts.isCallExpression(call) &&
    ts.isPropertyAccessExpression(call.expression) &&
    call.expression.name.text === 'flatMap' &&
    ts.isIdentifier(call.expression.expression) &&
    call.arguments.length === 1;
  if (!isFlatMap) {
    return null;
  }
  const callback = call.arguments[0];
  const isArrow = ts.isArrowFunction(callback) && callback.parameters.length === 1 && ts.isIdentifier(callback.parameters[0].name);
  if (!isArrow) {
    return null;
  }
  const parameter = callback.parameters[0].name.text;
  const body = unwrap(callback.body);
  const isField =
    ts.isPropertyAccessExpression(body) &&
    ts.isIdentifier(body.expression) &&
    body.expression.text === parameter;
  if (!isField) {
    return null;
  }
  return { rowsName: call.expression.expression.text, parameter, field: body.name.text };
}

function stateNameOf(rust, scope) {
  for (let current = scope; current !== null; current = current.parent) {
    for (const [name, binding] of current.names) {
      const isState = binding?.kind === 'state' && binding.rust === rust;
      if (isState) {
        return name;
      }
    }
  }
  return null;
}

function glyphFunctionOfBinding(binding) {
  if (binding === undefined) {
    return null;
  }
  return binding.glyphFunction ?? null;
}

function clipboardTextOf(statement) {
  const isStatement = statement !== undefined && ts.isExpressionStatement(statement);
  if (!isStatement) {
    return null;
  }
  const awaited = unwrap(statement.expression);
  if (!ts.isAwaitExpression(awaited)) {
    return null;
  }
  const call = unwrap(awaited.expression);
  const isCall = ts.isCallExpression(call) && call.arguments.length === 1;
  if (!isCall) {
    return null;
  }
  const callee = call.expression.getText();
  const isWrite = callee === 'navigator.clipboard.writeText';
  if (!isWrite) {
    return null;
  }
  return call.arguments[0];
}

function isAsyncFunction(node) {
  const modifiers = node.modifiers ?? [];
  return modifiers.some((modifier) => modifier.kind === K.AsyncKeyword);
}

function typeGuardOf(node) {
  const predicate = node.type;
  const isPredicate = predicate !== undefined && ts.isTypePredicateNode(predicate);
  if (!isPredicate) {
    return null;
  }
  const hasOneParameter = node.parameters.length === 1;
  if (!hasOneParameter) {
    return null;
  }
  const [parameter] = node.parameters;
  const isUnknown = parameter.type !== undefined && parameter.type.kind === K.UnknownKeyword;
  const isNamed = ts.isIdentifier(parameter.name) && ts.isIdentifier(predicate.parameterName);
  const isSameName = isNamed && parameter.name.text === predicate.parameterName.text;
  const isGuard = isUnknown && isSameName && predicate.type !== undefined;
  if (!isGuard) {
    return null;
  }
  return { name: parameter.name.text, type: predicate.type };
}

function isObjectList(node) {
  if (!ts.isArrayLiteralExpression(node)) {
    return false;
  }
  const hasElements = node.elements.length > 0;
  const areObjects = node.elements.every((element) => ts.isObjectLiteralExpression(unwrap(element)));
  return hasElements && areObjects;
}

const OPTIONAL_PROP_TYPES = new Set(['str', 'i32', 'f64', 'bool']);

function isTextLiteral(node) {
  return ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node);
}

function isChangeEventType(typeNode) {
  const isReference = typeNode !== undefined && ts.isTypeReferenceNode(typeNode);
  if (!isReference) {
    return false;
  }
  const name = typeNode.typeName.getText();
  return name === 'ChangeEvent' || name === 'React.ChangeEvent';
}

function isSubmitEventType(typeNode) {
  const isReference = typeNode !== undefined && ts.isTypeReferenceNode(typeNode);
  if (!isReference) {
    return false;
  }
  const name = typeNode.typeName.getText();
  return name === 'FormEvent' || name === 'React.FormEvent';
}

function isKeyboardEventType(typeNode) {
  const isReference = typeNode !== undefined && ts.isTypeReferenceNode(typeNode);
  if (!isReference) {
    return false;
  }
  const name = typeNode.typeName.getText();
  return name === 'KeyboardEvent' || name === 'React.KeyboardEvent';
}

function rustTypeOf(type) {
  if (type === 'vec:f64') {
    return 'Vec<f64>';
  }
  if (type === 'vec:String') {
    return 'Vec<String>';
  }
  const isEnum = type.startsWith('enum:');
  if (isEnum) {
    return type.slice('enum:'.length);
  }
  const isAction = type.startsWith('action:');
  if (isAction) {
    return type.slice('action:'.length);
  }
  const isSteps = type.startsWith('steps:');
  if (isSteps) {
    return `Vec<${type.slice('steps:'.length)}>`;
  }
  const isState = type.startsWith('state:');
  if (isState) {
    return type.slice('state:'.length);
  }
  const isNumberList = type.startsWith('vec:') && isNumber(type.slice('vec:'.length));
  if (isNumberList) {
    return `Vec<${type.slice('vec:'.length)}>`;
  }
  return type;
}

function isSessionConfigNode(node) {
  if (!ts.isObjectLiteralExpression(node)) {
    return false;
  }
  const keys = new Set();
  for (const property of node.properties) {
    const isNamed = property.name !== undefined && ts.isIdentifier(property.name);
    if (isNamed) {
      keys.add(property.name.text);
    }
  }
  return keys.has('reducer') && keys.has('script') && keys.has('initial');
}

const SESSION_FLAGS = new Map([
  ['isAutoplaying', 'is_autoplaying'],
  ['isFinished', 'is_finished'],
  ['isInView', 'is_in_view'],
]);

function copiedCode(item, code) {
  if (item.isRef === true) {
    return `*${code}`;
  }
  return item.code;
}

function lentCode(item, code) {
  if (item.isRef === true) {
    return item.code;
  }
  return `&${code}`;
}

const ARITHMETIC_TOKENS = new Set([K.PercentToken, K.PlusToken, K.MinusToken, K.AsteriskToken, K.SlashToken]);

function isPlaceParameter(body, name) {
  if (body === undefined) {
    return false;
  }
  const names = new Set([name]);
  const isPlaceName = (node) => ts.isIdentifier(node) && names.has(node.text);
  const isLength = (node) => ts.isPropertyAccessExpression(node) && node.name.text === 'length';
  let isPlace = false;
  const visit = (node) => {
    const isDeclaration = ts.isVariableDeclaration(node) && ts.isIdentifier(node.name) && node.initializer !== undefined;
    if (isDeclaration) {
      const initializer = unwrap(node.initializer);
      const isStep = ts.isBinaryExpression(initializer) && isPlaceName(unwrap(initializer.left));
      if (isStep) {
        names.add(node.name.text);
      }
    }
    const isPick = ts.isElementAccessExpression(node) && isPlaceName(unwrap(node.argumentExpression));
    const isArithmetic = ts.isBinaryExpression(node) && ARITHMETIC_TOKENS.has(node.operatorToken.kind);
    const meetsLength = isArithmetic && isPlaceName(unwrap(node.left)) && isLength(unwrap(node.right));
    if (isPick || meetsLength) {
      isPlace = true;
    }
    ts.forEachChild(node, visit);
  };
  visit(body);
  return isPlace;
}

function isIndexOnlyArrow(node) {
  const arrow = unwrap(node);
  const isTwoParameterArrow = ts.isArrowFunction(arrow) && arrow.parameters.length === 2;
  if (!isTwoParameterArrow) {
    return false;
  }
  const [entry, index] = arrow.parameters;
  const isUnusedEntry = ts.isIdentifier(entry.name) && entry.name.text.startsWith('_');
  const isNamedIndex = ts.isIdentifier(index.name);
  const isExpressionBody = ts.isExpression(arrow.body);
  return isUnusedEntry && isNamedIndex && isExpressionBody;
}

function moduleObjectOf(source, name) {
  for (const statement of source.statements) {
    if (!ts.isVariableStatement(statement)) {
      continue;
    }
    for (const declaration of statement.declarationList.declarations) {
      const isNamed = ts.isIdentifier(declaration.name) && declaration.name.text === name;
      if (!isNamed) {
        continue;
      }
      const initial = unwrap(declaration.initializer);
      const isObject = initial !== undefined && ts.isObjectLiteralExpression(initial);
      if (!isObject) {
        return null;
      }
      return initial;
    }
  }
  return null;
}

function isDerivedKept(binding, seen = new Set()) {
  if (binding.isRead === true) {
    return true;
  }
  if (seen.has(binding)) {
    return false;
  }
  seen.add(binding);
  const readers = binding.readers ?? new Set();
  for (const reader of readers) {
    if (isDerivedKept(reader, seen)) {
      return true;
    }
  }
  return false;
}

function isFillArrow(node) {
  const arrow = unwrap(node);
  const isArrow = ts.isArrowFunction(arrow) && arrow.parameters.length === 0;
  return isArrow && ts.isExpression(arrow.body);
}

function isArrayFromCall(node) {
  const isCall = ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression);
  if (!isCall) {
    return false;
  }
  const callee = node.expression;
  const isArray = ts.isIdentifier(callee.expression) && callee.expression.text === 'Array';
  return isArray && callee.name.text === 'from';
}

function isLocalExportList(statement) {
  const isExport = ts.isExportDeclaration(statement);
  const hasNoSource = isExport && statement.moduleSpecifier === undefined;
  const isValueList = hasNoSource && !statement.isTypeOnly;
  const clause = isValueList ? statement.exportClause : undefined;
  const isNamedList = clause !== undefined && ts.isNamedExports(clause);
  if (!isNamedList) {
    return false;
  }
  return clause.elements.every((element) => element.propertyName === undefined && !element.isTypeOnly);
}

function listedExportsOf(statements) {
  const names = new Set();
  for (const statement of statements) {
    const isLocalList = isLocalExportList(statement);
    if (!isLocalList) {
      continue;
    }
    for (const element of statement.exportClause.elements) {
      names.add(element.name.text);
    }
  }
  return names;
}

function declaredNameOf(node) {
  if (ts.isVariableStatement(node)) {
    const declarations = node.declarationList.declarations;
    const isOne = declarations.length === 1 && ts.isIdentifier(declarations[0].name);
    if (!isOne) {
      return null;
    }
    return declarations[0].name.text;
  }
  const isNamed = node.name !== undefined && ts.isIdentifier(node.name);
  if (!isNamed) {
    return null;
  }
  return node.name.text;
}

function singleConstDeclaration(statement) {
  const isVariables = ts.isVariableStatement(statement);
  if (!isVariables) {
    return null;
  }
  const list = statement.declarationList;
  const isConst = (list.flags & ts.NodeFlags.Const) !== 0;
  const isOne = list.declarations.length === 1;
  const [declaration] = list.declarations;
  const isNamed = isConst && isOne && ts.isIdentifier(declaration.name);
  const hasValue = isNamed && declaration.initializer !== undefined;
  if (!hasValue) {
    return null;
  }
  return declaration;
}

function holdsPart(node) {
  let opening = null;
  if (ts.isJsxElement(node)) {
    opening = node.openingElement;
  }
  if (ts.isJsxSelfClosingElement(node)) {
    opening = node;
  }
  if (opening !== null) {
    const tag = opening.tagName;
    const isHost = ts.isIdentifier(tag) && /^[a-z]/.test(tag.text);
    if (!isHost) {
      return true;
    }
  }
  let found = false;
  ts.forEachChild(node, (child) => {
    if (holdsPart(child)) {
      found = true;
    }
  });
  return found;
}

function isStyleTypeNode(node) {
  const isReference = ts.isTypeReferenceNode(node);
  if (!isReference) {
    return false;
  }
  const name = node.typeName.getText();
  return name === 'React.CSSProperties' || name === 'CSSProperties';
}

function isEnumListType(type) {
  return type.startsWith('vec:enum:');
}

function listEntryType(type) {
  if (type.startsWith('array:')) {
    return type.slice('array:'.length);
  }
  if (type.startsWith('vec:')) {
    return type.slice('vec:'.length);
  }
  return null;
}

function isPresenceAttribute(attribute) {
  if (ts.isJsxSpreadAttribute(attribute)) {
    return true;
  }
  const name = attribute.name.getText();
  const isLook = name === 'initial' || name === 'animate' || name === 'exit';
  const expression = attribute.initializer?.expression;
  const isAccess = isLook && expression !== undefined && ts.isPropertyAccessExpression(expression);
  return isAccess && expression.name.text === name;
}

function soleAssignmentTo(statement, name) {
  let inner = statement;
  const isBlock = ts.isBlock(inner);
  if (isBlock) {
    if (inner.statements.length !== 1) {
      return null;
    }
    [inner] = inner.statements;
  }
  const isExpression = ts.isExpressionStatement(inner);
  if (!isExpression) {
    return null;
  }
  const assignment = inner.expression;
  const isAssignment = ts.isBinaryExpression(assignment) && assignment.operatorToken.kind === K.EqualsToken;
  const isToName = isAssignment && ts.isIdentifier(assignment.left) && assignment.left.text === name;
  if (!isToName) {
    return null;
  }
  return assignment.right;
}

function assignsName(node, name) {
  const isAssignment = ts.isBinaryExpression(node) && node.operatorToken.kind === K.EqualsToken;
  const isToName = isAssignment && ts.isIdentifier(node.left) && node.left.text === name;
  if (isToName) {
    return true;
  }
  let found = false;
  ts.forEachChild(node, (child) => {
    if (assignsName(child, name)) {
      found = true;
    }
  });
  return found;
}

function letChoiceOf(statements, index) {
  const statement = statements[index];
  const isVariables = ts.isVariableStatement(statement);
  if (!isVariables) {
    return null;
  }
  const list = statement.declarationList;
  const isLet = (list.flags & ts.NodeFlags.Let) !== 0;
  const isOne = list.declarations.length === 1;
  const [declaration] = list.declarations;
  const isNamed = isLet && isOne && ts.isIdentifier(declaration.name);
  if (!isNamed) {
    return null;
  }
  const name = declaration.name.text;
  const tests = [];
  let next = index + 1;
  while (next < statements.length) {
    const candidate = statements[next];
    const isPlainIf = ts.isIfStatement(candidate) && candidate.elseStatement === undefined;
    if (!isPlainIf) {
      break;
    }
    const assigned = soleAssignmentTo(candidate.thenStatement, name);
    if (assigned === null) {
      break;
    }
    tests.push({ test: candidate.expression, assigned });
    next += 1;
  }
  if (tests.length === 0) {
    return null;
  }
  const rest = statements.slice(next);
  const isAssignedLater = rest.some((later) => assignsName(later, name));
  if (isAssignedLater) {
    return null;
  }
  const factory = ts.factory;
  let chosen = declaration.initializer ?? factory.createIdentifier('undefined');
  for (const { test, assigned } of tests) {
    chosen = factory.createConditionalExpression(test, undefined, assigned, undefined, chosen);
  }
  const constant = factory.createVariableDeclaration(declaration.name, undefined, declaration.type, chosen);
  const constants = factory.createVariableDeclarationList([constant], ts.NodeFlags.Const);
  const synthetic = factory.createVariableStatement(undefined, constants);
  chosen.parent = constant;
  constant.parent = constants;
  constants.parent = synthetic;
  synthetic.parent = statement.parent;
  return { statement: synthetic, ifCount: tests.length };
}

function isPresenceObject(node) {
  const names = new Set();
  for (const property of node.properties) {
    const isPlain = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
    if (!isPlain) {
      return false;
    }
    names.add(property.name.text);
  }
  const known = ['initial', 'animate', 'exit', 'transition'];
  const isKnown = [...names].every((name) => known.includes(name));
  const hasLooks = names.has('initial') && names.has('animate') && names.has('exit');
  return isKnown && hasLooks;
}

function isPresencePropsType(type) {
  const isPick = ts.isTypeReferenceNode(type) && ts.isIdentifier(type.typeName) && type.typeName.text === 'Pick';
  if (!isPick) {
    return false;
  }
  const [picked] = type.typeArguments ?? [];
  const isMotionProps = picked !== undefined && ts.isTypeReferenceNode(picked) && ts.isIdentifier(picked.typeName) && picked.typeName.text === 'MotionProps';
  return isMotionProps;
}

const SESSION_PATH = 'hooks::use_session';

function textLiteralOf(node) {
  const isText = ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node);
  if (!isText) {
    return null;
  }
  return node.text;
}

function sessionStepArgsOf(type) {
  const isReference = ts.isTypeReferenceNode(type) && ts.isIdentifier(type.typeName);
  const isStep = isReference && type.typeName.text === 'SessionStep';
  const args = type.typeArguments ?? [];
  const hasBoth = args.length === 2;
  if (!isStep || !hasBoth) {
    return null;
  }
  return args;
}

function soleReturnOf(statements) {
  let list = statements;
  const isBlock = list.length === 1 && ts.isBlock(list[0]);
  if (isBlock) {
    list = list[0].statements;
  }
  const isSole = list.length === 1 && ts.isReturnStatement(list[0]);
  if (!isSole) {
    return null;
  }
  return list[0];
}

function actionFieldsRead(node, actionName) {
  const read = new Set();
  const visit = (child) => {
    const isRead = ts.isPropertyAccessExpression(child) && ts.isIdentifier(child.expression) && child.expression.text === actionName;
    if (isRead) {
      read.add(child.name.text);
    }
    ts.forEachChild(child, visit);
  };
  visit(node);
  return read;
}

function sessionStateTypesOf(source) {
  const states = new Set();
  const addName = (typeNode) => {
    const isNamed = typeNode !== undefined && ts.isTypeReferenceNode(typeNode) && ts.isIdentifier(typeNode.typeName);
    if (isNamed) {
      states.add(typeNode.typeName.text);
    }
  };
  const visit = (node) => {
    const isReference = ts.isTypeReferenceNode(node) && ts.isIdentifier(node.typeName);
    const isSession = isReference && (node.typeName.text === 'SessionStep' || node.typeName.text === 'SessionConfig');
    if (isSession) {
      const [state] = node.typeArguments ?? [];
      addName(state);
    }
    const isReducer = ts.isFunctionDeclaration(node) && node.name?.text === 'reducer' && node.parameters.length === 2;
    if (isReducer) {
      addName(node.parameters[0].type);
    }
    ts.forEachChild(node, visit);
  };
  visit(source);
  return states;
}

function ownedType(type, owner) {
  if (type === 'str') {
    return 'String';
  }
  if (type === 'array:str') {
    return 'vec:String';
  }
  const isEnumList = type.startsWith('array:enum:');
  if (isEnumList) {
    return `vec:${type.slice('array:'.length)}`;
  }
  const isOptional = type.startsWith('option:');
  if (isOptional) {
    const inner = ownedType(type.slice('option:'.length), owner);
    return `option:${inner}`;
  }
  const isBorrowed = type.startsWith('array:') || type.startsWith('struct:');
  if (isBorrowed) {
    skip(`${owner} holds a ${type}, which a state does not own yet`);
  }
  return type;
}

function isMouseEventType(typeNode) {
  const isReference = typeNode !== undefined && ts.isTypeReferenceNode(typeNode);
  if (!isReference) {
    return false;
  }
  const name = typeNode.typeName.getText();
  return name === 'MouseEvent' || name === 'React.MouseEvent';
}

function isPointerEventType(typeNode) {
  const isReference = typeNode !== undefined && ts.isTypeReferenceNode(typeNode);
  if (!isReference) {
    return false;
  }
  const name = typeNode.typeName.getText();
  return name === 'PointerEvent' || name === 'React.PointerEvent';
}

export function translateFile(input, flavour) {
  const unit = new Unit(input, flavour);
  return unit.run();
}

class Unit {
  constructor(input, flavour) {
    this.input = input;
    this.flavour = flavour;
    this.isLeptos = flavour === 'leptos';
    this.texts = FLAVOUR_TEXTS[flavour];
    this.crateName = this.texts.crateName;
    const text = withoutMemoWrappers(input.file, input.source);
    this.source = ts.createSourceFile(input.file, text, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
    this.scope = new Scope();
    this.crateUses = new Set();
    this.icons = new Set();
    this.itemUses = new Map();
    this.items = [];
    this.privateEnums = [];
    this.helpers = [];
    this.swapDerivedSources = [];
    this.helperNames = new Set();
    this.privateStructs = new Set();
    this.partDepth = 0;
    this.calledDepth = 0;
    this.structs = new Map();
    this.inlineStructs = new Map();
    this.comparedStructs = new Set();
    this.copiedStructs = new Set();
    this.stateStructs = new Set();
    this.structModules = new Map();
    this.enumModules = new Map();
    this.enumGuesses = new Set();
    this.optionLocals = [];
    this.enums = new Map();
    this.enumOrigins = new Map();
    this.unions = new Map();
    this.recordStructs = new Map();
    this.actionEnums = new Map();
    this.actionModules = new Map();
    this.actionGuesses = new Set();
    this.missing = [];
    this.needsIconTypes = false;
    this.functions = new Map();
    this.component = null;
    this.kind = input.kind ?? 'component';
    this.siblings = input.siblings ?? {};
    this.reactiveProps = input.reactiveProps ?? new Set();
    this.ownedTextProps = input.ownedTextProps ?? new Set();
    this.hashedEnums = input.hashedEnums ?? new Set();
    this.floatParamKeys = input.floatParams ?? new Set();
    this.fileKey = String(input.file ?? '');
    this.itemComparedStructs = input.comparedStructs ?? new Set();
    this.childModules = input.modules ?? [];
    this.exports = {};
    this.exportedFunctions = [];
    this.namedComponents = [];
    this.currentFrame = null;
    this.loopDepth = 0;
  }

  run() {
    this.collect();
    const components = this.translateComponents();
    for (const binding of this.exportedFunctions) {
      this.translateFunction(binding);
    }
    const code = this.render(components);
    const namesCrate = code.includes(`${this.crateName}::`);
    const exports = this.exportRow();
    return { code, namesCrate, exports };
  }

  translateComponents() {
    const nodes = [...this.namedComponents];
    if (this.component !== null) {
      nodes.push(this.component);
    }
    nodes.sort((first, second) => first.pos - second.pos);
    const components = [];
    for (const node of nodes) {
      const component = this.translateComponent(node);
      components.push(component);
    }
    return components;
  }

  exportRow() {
    const structs = [...this.structs.entries()];
    const enums = [...this.enums.entries()];
    const unions = [...this.unions.entries()];
    const records = [...this.recordStructs.entries()];
    const actions = [...this.actionEnums.entries()];
    const enumOrigins = [...this.enumOrigins.entries()];
    const ownEnums = [...this.enums.keys()].filter((name) => !this.enumModules.has(name));
    const ownActions = [...this.actionEnums.keys()].filter((name) => !this.actionModules.has(name));
    return { exports: this.exports, structs, enums, unions, records, actions, enumOrigins, ownEnums, ownActions };
  }

  collect() {
    const statements = this.source.statements;
    this.stateTypes = sessionStateTypesOf(this.source);
    for (const statement of statements) {
      if (ts.isImportDeclaration(statement)) {
        this.collectImport(statement);
      }
    }
    if (this.missing.length > 0) {
      const names = this.missing.join(', ');
      throw new Skip(`needs ${names}`, this.missing);
    }
    this.collectListUnions(statements);
    this.listedExports = listedExportsOf(statements);
    for (const statement of statements) {
      this.collectStatement(statement);
    }
    const needsDefault = this.kind !== 'module';
    const lacksDefault = this.component === null;
    if (needsDefault && lacksDefault) {
      skip('no default export component');
    }
  }

  collectImport(statement) {
    const module = statement.moduleSpecifier.text;
    const clause = statement.importClause;
    if (clause === undefined) {
      const isStylesheet = /\.css$/.test(module);
      if (isStylesheet) {
        skip(`imports the stylesheet ${module}`);
      }
      return;
    }
    const sibling = this.siblings[module];
    const typeRow = MODULES[module] ?? sibling;
    if (clause.isTypeOnly) {
      if (typeRow !== undefined) {
        this.bindTypeImports(module, typeRow, clause);
      }
      return;
    }
    if (module === 'react') {
      this.collectReactImport(clause);
      return;
    }
    const row = MODULES[module] ?? this.siblings[module];
    if (row === undefined) {
      const hasValues = this.importsValues(clause);
      if (hasValues) {
        this.missing.push(module);
      }
      return;
    }
    if (clause.name !== undefined) {
      skip(`default import from ${module}`);
    }
    const bindings = clause.namedBindings;
    if (bindings === undefined) {
      return;
    }
    if (!ts.isNamedImports(bindings)) {
      skip(`namespace import of ${module}`);
    }
    for (const element of bindings.elements) {
      const exported = (element.propertyName ?? element.name).text;
      const local = element.name.text;
      if (element.isTypeOnly) {
        this.bindTypeImport(module, typeRow, exported, local);
        continue;
      }
      this.bindImport(module, row, exported, local);
    }
  }

  bindTypeImports(module, row, clause) {
    const bindings = clause.namedBindings;
    const isNamed = bindings !== undefined && ts.isNamedImports(bindings);
    if (!isNamed) {
      return;
    }
    for (const element of bindings.elements) {
      const exported = (element.propertyName ?? element.name).text;
      const local = element.name.text;
      this.bindTypeImport(module, row, exported, local);
    }
  }

  bindTypeImport(module, row, exported, local) {
    const exportRow = row.exports[exported];
    if (exportRow === undefined) {
      return;
    }
    const isMotionType = exportRow.kind === 'motion-type';
    if (isMotionType) {
      this.scope.set(local, { kind: 'motion-type', name: exportRow.name });
      return;
    }
    const isType = exportRow.kind === 'enum-type' || exportRow.kind === 'struct-type' || exportRow.kind === 'action-type';
    if (!isType) {
      return;
    }
    this.scope.set(local, { ...exportRow, module, row });
    const isPart = MODULES[module] !== undefined;
    if (isPart) {
      this.adoptEnums(row, true);
      return;
    }
    this.adoptStructs(row);
  }

  importsValues(clause) {
    if (clause.name !== undefined) {
      return true;
    }
    const bindings = clause.namedBindings;
    if (bindings === undefined) {
      return false;
    }
    if (!ts.isNamedImports(bindings)) {
      return true;
    }
    return bindings.elements.some((element) => !element.isTypeOnly);
  }

  collectReactImport(clause) {
    const bindings = clause.namedBindings;
    if (clause.name !== undefined) {
      skip('imports React itself');
    }
    if (bindings === undefined) {
      return;
    }
    if (!ts.isNamedImports(bindings)) {
      skip('imports React as a namespace');
    }
    for (const element of bindings.elements) {
      if (element.isTypeOnly) {
        continue;
      }
      const exported = (element.propertyName ?? element.name).text;
      if (exported === 'Fragment') {
        this.scope.set(element.name.text, { kind: 'fragment' });
        continue;
      }
      const isKnown = REACT_EXPORTS.has(exported);
      const isTypeName = /^[A-Z]/.test(exported);
      if (isTypeName) {
        continue;
      }
      if (!isKnown) {
        this.missing.push(`react ${exported}`);
        continue;
      }
      this.scope.set(element.name.text, { kind: 'hook', name: exported });
    }
  }

  bindImport(module, row, exported, local) {
    if (row.exports === 'icons') {
      const knownIcons = this.input.icons;
      const isKnownIcon = knownIcons === undefined || knownIcons.has(exported);
      const isTypeName = exported === 'Icon' || exported === 'IconProps';
      if (isTypeName) {
        return;
      }
      if (!isKnownIcon) {
        skip(`the icon ${exported} has no Rust version`);
      }
      this.scope.set(local, { kind: 'icon', rust: exported });
      return;
    }
    const exportRow = row.exports[exported];
    if (exportRow === undefined) {
      const isTypeName = /^[A-Z][a-zA-Z]*(Props|Variant|Size|Type)$/.test(exported);
      if (isTypeName) {
        return;
      }
      this.missing.push(`${module}#${exported}`);
      return;
    }
    const isNamespace = exportRow.kind === 'namespace';
    if (isNamespace) {
      this.scope.set(local, { kind: 'namespace', parts: exportRow.parts, module, row });
      return;
    }
    this.scope.set(local, { ...exportRow, module, row });
    this.adoptStructs(row);
  }

  adoptStructs(row) {
    const structs = row.structs ?? [];
    for (const [name, fields] of structs) {
      this.structs.set(name, fields);
      this.structModules.set(name, row.path);
    }
    const unions = row.unions ?? [];
    for (const [name, union] of unions) {
      this.unions.set(name, union);
    }
    const records = row.records ?? [];
    for (const [name, record] of records) {
      this.recordStructs.set(name, record);
    }
    const actions = row.actions ?? [];
    for (const [name, action] of actions) {
      this.actionEnums.set(name, action);
      const isKnown = this.actionModules.has(name);
      const isOwn = row.ownActions === undefined || row.ownActions.includes(name);
      const isGuess = this.actionGuesses.has(name);
      const declares = isOwn && isGuess;
      if (declares) {
        this.actionModules.set(name, row.path);
        this.actionGuesses.delete(name);
        continue;
      }
      if (isKnown) {
        continue;
      }
      this.actionModules.set(name, row.path);
      if (!isOwn) {
        this.actionGuesses.add(name);
      }
    }
    this.adoptEnums(row);
  }

  adoptEnums(row, isPart = false) {
    const enums = row.enums ?? [];
    const origins = new Map(row.enumOrigins ?? []);
    for (const [name, enumType] of enums) {
      this.enums.set(name, enumType);
      let origin = origins.get(name);
      if (isPart) {
        origin = row.path;
      }
      if (origin !== undefined) {
        this.enumOrigins.set(name, origin);
        this.enumModules.set(name, origin);
        continue;
      }
      const isKnown = this.enumModules.has(name);
      const isOwn = row.ownEnums === undefined || row.ownEnums.includes(name);
      const isGuess = this.enumGuesses.has(name);
      const declares = isOwn && isGuess;
      if (declares) {
        this.enumModules.set(name, row.path);
        this.enumGuesses.delete(name);
        continue;
      }
      if (isKnown) {
        continue;
      }
      this.enumModules.set(name, row.path);
      if (!isOwn) {
        this.enumGuesses.add(name);
      }
    }
  }

  useItem(path, name) {
    const names = this.itemUses.get(path) ?? new Set();
    names.add(name);
    this.itemUses.set(path, names);
  }

  useCrate(name) {
    this.crateUses.add(name);
  }

  useIcon(name) {
    this.icons.add(name);
  }

  collectStatement(statement) {
    if (ts.isImportDeclaration(statement)) {
      return;
    }
    const isDirective = ts.isExpressionStatement(statement) && ts.isStringLiteral(statement.expression);
    if (isDirective) {
      return;
    }
    const isTypeOnly = ts.isInterfaceDeclaration(statement);
    if (isTypeOnly) {
      return;
    }
    if (ts.isTypeAliasDeclaration(statement)) {
      this.collectTypeAlias(statement);
      return;
    }
    if (ts.isVariableStatement(statement)) {
      this.collectVariables(statement);
      return;
    }
    if (ts.isFunctionDeclaration(statement)) {
      this.collectFunction(statement);
      return;
    }
    const isLocalList = isLocalExportList(statement);
    if (isLocalList) {
      return;
    }
    if (ts.isExportDeclaration(statement)) {
      skip('re-exports names');
    }
    if (ts.isExportAssignment(statement)) {
      skip('export assignment');
    }
    skip(`module statement ${kindName(statement)}`);
  }

  isExported(node) {
    const modifiers = ts.getModifiers(node) ?? [];
    const hasKeyword = modifiers.some((modifier) => modifier.kind === K.ExportKeyword);
    if (hasKeyword) {
      return true;
    }
    const name = declaredNameOf(node);
    const listed = this.listedExports ?? new Set();
    return name !== null && listed.has(name);
  }

  isDefault(node) {
    const modifiers = ts.getModifiers(node) ?? [];
    return modifiers.some((modifier) => modifier.kind === K.DefaultKeyword);
  }

  unionTexts(members) {
    const values = [];
    for (const member of members) {
      const isText = ts.isLiteralTypeNode(member) && ts.isStringLiteral(member.literal);
      if (isText) {
        values.push(member.literal.text);
        continue;
      }
      const isNamed = ts.isTypeReferenceNode(member) && ts.isIdentifier(member.typeName);
      if (!isNamed) {
        return null;
      }
      const binding = this.scope.get(member.typeName.text);
      const isUnion = binding !== undefined && binding.kind === 'union-type';
      if (!isUnion) {
        return null;
      }
      values.push(...binding.values);
    }
    return values;
  }

  collectTypeAlias(statement) {
    const name = statement.name.text;
    const type = statement.type;
    const isPresenceProps = isPresencePropsType(type);
    if (isPresenceProps) {
      this.scope.set(name, { kind: 'motion-type', name: 'PresenceProps' });
      return;
    }
    const stepArgs = sessionStepArgsOf(type);
    if (stepArgs !== null) {
      this.scope.set(name, { kind: 'step-type', statement, rust: name, args: stepArgs, state: null, action: null });
      return;
    }
    const isListUnion = listUnionSourceOf(type) !== null;
    if (isListUnion) {
      return;
    }
    if (ts.isUnionTypeNode(type)) {
      const members = type.types;
      const values = this.unionTexts(members);
      if (values !== null) {
        this.scope.set(name, { kind: 'union-type', statement, rust: name, values, enumType: null });
        return;
      }
      const areNumbers = members.every((member) => {
        if (!ts.isLiteralTypeNode(member)) {
          return false;
        }
        const literal = member.literal;
        const isNumeric = ts.isNumericLiteral(literal);
        const isNegative = ts.isPrefixUnaryExpression(literal) && ts.isNumericLiteral(literal.operand);
        return isNumeric || isNegative;
      });
      if (areNumbers) {
        this.scope.set(name, { kind: 'type', type: 'i32', alias: name });
        this.items.push({ order: statement.pos, code: `type ${name} = i32;` });
        return;
      }
      const tag = unionTagOf(members);
      const isAction = tag !== null && tag.key === 'type';
      if (isAction) {
        this.scope.set(name, { kind: 'action-union', statement, members, tag, rust: name, isWritten: false });
        return;
      }
      if (tag !== null) {
        this.scope.set(name, { kind: 'object-union', statement, members, tag, rust: name, struct: null });
        return;
      }
    }
    const singleTag = ts.isTypeLiteralNode(type) ? tagTextOf(type, 'type') : null;
    if (singleTag !== null) {
      const tag = { key: 'type', values: [singleTag] };
      this.scope.set(name, { kind: 'action-union', statement, members: [type], tag, rust: name, isWritten: false });
      return;
    }
    if (ts.isTypeLiteralNode(type)) {
      this.scope.set(name, { kind: 'object-type', statement, literal: type, rust: name, struct: null });
      return;
    }
    this.scope.set(name, { kind: 'type-unknown', name });
  }

  collectListUnions(statements) {
    this.listUnions = new Map();
    for (const statement of statements) {
      const isAlias = ts.isTypeAliasDeclaration(statement);
      if (!isAlias) {
        continue;
      }
      const listName = listUnionSourceOf(statement.type);
      if (listName === null) {
        continue;
      }
      const texts = textListOfConstant(statements, listName);
      if (texts === null) {
        skip(`${statement.name.text} spells the entries of ${listName}, which holds no texts`);
      }
      const name = statement.name.text;
      const binding = { kind: 'union-type', statement, rust: name, values: texts, enumType: null };
      this.scope.set(name, binding);
      this.listUnions.set(listName, binding);
    }
  }

  enumOfType(binding) {
    if (binding.enumType !== null) {
      return binding.enumType;
    }
    const { statement, values, rust: name } = binding;
    const variants = {};
    const taken = new Set();
    for (const text of values) {
      const variant = variantName(text);
      const isIdentifier = /^[A-Z][A-Za-z0-9]*$/.test(variant);
      if (!isIdentifier) {
        skip(`${name} has the value '${text}', which names no variant`);
      }
      if (taken.has(variant)) {
        skip(`${name} has two values named ${variant}`);
      }
      taken.add(variant);
      variants[text] = variant;
    }
    const isExported = this.isExported(statement);
    const visibility = visibilityOf(isExported);
    const lines = Object.values(variants).map((variant) => `    ${variant},`);
    let derives = 'Clone, Copy, PartialEq, Eq';
    if (this.hashedEnums.has(name)) {
      derives = `${derives}, Hash`;
    }
    const code = `#[derive(${derives})]\n${visibility}enum ${name} {\n${lines.join('\n')}\n}`;
    this.items.push({ order: statement.pos, code });
    const enumType = { name, variants };
    binding.enumType = enumType;
    this.enums.set(name, enumType);
    this.enumModules.delete(name);
    if (!isExported) {
      this.privateEnums.push(enumType);
    }
    if (isExported) {
      this.exports[name] = { kind: 'enum-type', rust: name, variants };
    }
    return enumType;
  }

  enumTypeOf(typeName) {
    const binding = this.scope.get(typeName);
    if (binding === undefined) {
      return null;
    }
    if (binding.kind === 'union-type') {
      return this.enumOfType(binding);
    }
    if (binding.kind === 'enum-type') {
      this.useItem(binding.row.path, binding.rust);
      return this.enums.get(binding.rust);
    }
    return null;
  }

  declaredEnum(typeNode) {
    const isNamed = typeNode !== undefined && ts.isTypeReferenceNode(typeNode) && ts.isIdentifier(typeNode.typeName);
    if (!isNamed) {
      return null;
    }
    const hasArguments = typeNode.typeArguments !== undefined;
    if (hasArguments) {
      return null;
    }
    return this.enumTypeOf(typeNode.typeName.text);
  }

  enumValue(type, node, owner) {
    const name = type.slice('enum:'.length);
    const enumType = this.enums.get(name);
    if (enumType === undefined) {
      skip(`${owner} holds a value of ${name}, which is not written`);
    }
    const inner = unwrap(node);
    const isText = ts.isStringLiteral(inner) || ts.isNoSubstitutionTemplateLiteral(inner);
    const isNumber = ts.isNumericLiteral(inner);
    const isKey = isText || isNumber;
    const constant = this.enumConstantOf(inner, type);
    if (constant !== null) {
      return constant;
    }
    if (!isKey) {
      skip(`${owner} holds something else than a text of ${name}`);
    }
    const variant = enumType.variants[inner.text];
    if (variant === undefined) {
      skip(`${owner} holds '${inner.text}', which ${name} lacks`);
    }
    this.useSiblingEnum(name);
    return `${name}::${variant}`;
  }

  useSiblingEnum(name) {
    const module = this.enumModules.get(name);
    if (module !== undefined) {
      this.useItem(module, name);
    }
  }

  enumConstantOf(node, type) {
    if (!ts.isIdentifier(node)) {
      return null;
    }
    const binding = this.scope.get(node.text);
    const isConstant = binding !== undefined && binding.kind === 'const' && binding.type === type;
    if (!isConstant) {
      return null;
    }
    this.useConstant(binding);
    return binding.rust;
  }

  structOfType(binding) {
    if (binding.struct === null) {
      this.collectStructType(binding);
    }
    return binding.struct;
  }

  collectStateStruct(binding, isExported) {
    const { statement, literal, rust: name } = binding;
    const fieldTypes = new Map();
    for (const member of literal.members) {
      const isNamed = ts.isPropertySignature(member) && ts.isIdentifier(member.name);
      if (!isNamed) {
        skip(`state ${name} with ${kindName(member)}`);
      }
      const key = member.name.text;
      const owner = `${name}.${key}`;
      let type = ownedType(this.declaredFieldType(member.type, owner), owner);
      const isOptional = member.questionToken !== undefined;
      if (isOptional) {
        type = `option:${type}`;
      }
      fieldTypes.set(key, { rust: localName(key), type });
    }
    this.stateStructs.add(name);
    this.defineStruct(name, fieldTypes, isExported, statement.pos);
    binding.struct = name;
    if (isExported) {
      this.exports[name] = { kind: 'struct-type', rust: name, struct: name, isState: true };
    }
  }

  isStateCopy(name) {
    const stateTypes = this.input.stateTypes;
    const isHeld = stateTypes !== undefined && stateTypes.has(name);
    if (!isHeld) {
      return false;
    }
    const fields = this.structs.get(name);
    if (fields === undefined) {
      return false;
    }
    return [...fields.values()].every((field) => isCopyType(field.type));
  }

  useSiblingStructs(spelled) {
    for (const match of spelled.matchAll(/[A-Z][A-Za-z0-9]*/g)) {
      const name = match[0];
      const imported = this.scope.get(name);
      const isImported = imported !== undefined && imported.row !== undefined;
      if (isImported) {
        this.useItem(imported.row.path, name);
        continue;
      }
      const module = this.structModules.get(name);
      if (module !== undefined) {
        this.useItem(module, name);
        continue;
      }
      this.useSiblingEnum(name);
    }
  }

  stateStructOf(typeNode) {
    const isNamed = typeNode !== undefined && ts.isTypeReferenceNode(typeNode) && ts.isIdentifier(typeNode.typeName);
    if (!isNamed) {
      return null;
    }
    const binding = this.scope.get(typeNode.typeName.text);
    if (binding === undefined) {
      return null;
    }
    const isImportedState = binding.kind === 'struct-type' && binding.isState === true;
    if (isImportedState) {
      this.useItem(binding.row.path, binding.rust);
      this.stateStructs.add(binding.rust);
      return binding.rust;
    }
    const isOwnState = binding.kind === 'object-type' && this.stateTypes?.has(binding.rust) === true;
    if (!isOwnState) {
      return null;
    }
    return this.structOfType(binding);
  }

  actionEnumOf(binding) {
    if (binding === undefined) {
      return null;
    }
    const isImported = binding.kind === 'action-type';
    if (isImported) {
      this.useItem(binding.row.path, binding.rust);
      return binding.rust;
    }
    if (binding.kind !== 'action-union') {
      return null;
    }
    const name = binding.rust;
    if (binding.isWritten) {
      return name;
    }
    const { statement, members, tag } = binding;
    const isExported = this.isExported(statement);
    const variants = new Map();
    const lines = [];
    for (const [index, member] of members.entries()) {
      const text = tag.values[index];
      const variant = variantName(text);
      const isIdentifier = /^[A-Z][A-Za-z0-9]*$/.test(variant);
      if (!isIdentifier) {
        skip(`${name} has the type '${text}', which names no variant`);
      }
      const fields = new Map();
      for (const property of member.members) {
        const isNamed = ts.isPropertySignature(property) && ts.isIdentifier(property.name);
        if (!isNamed) {
          skip(`action ${name} with ${kindName(property)}`);
        }
        const key = property.name.text;
        if (key === tag.key) {
          continue;
        }
        const owner = `${name}.${key}`;
        let type = ownedType(this.declaredFieldType(property.type, owner), owner);
        const isOptional = property.questionToken !== undefined;
        if (isOptional) {
          type = `option:${type}`;
        }
        fields.set(key, { rust: localName(key), type });
      }
      variants.set(text, { variant, fields });
      const hasFields = fields.size > 0;
      if (!hasFields) {
        lines.push(`    ${variant},`);
        continue;
      }
      const fieldTexts = [...fields.values()].map((field) => `${field.rust}: ${rustType(field.type)}`);
      lines.push(`    ${variant} { ${fieldTexts.join(', ')} },`);
    }
    this.actionEnums.set(name, { variants });
    binding.isWritten = true;
    const visibility = visibilityOf(isExported);
    const code = `#[derive(Clone, PartialEq)]\n${visibility}enum ${name} {\n${lines.join('\n')}\n}`;
    this.items.push({ order: statement.pos, code });
    if (isExported) {
      this.exports[name] = { kind: 'action-type', rust: name };
    }
    return name;
  }

  collectStructType(binding) {
    const { statement, literal, rust: name } = binding;
    const isExported = this.isExported(statement);
    const isState = this.stateTypes?.has(name) === true;
    if (isState) {
      this.collectStateStruct(binding, isExported);
      return;
    }
    const fieldTypes = new Map();
    for (const member of literal.members) {
      if (!ts.isPropertySignature(member)) {
        skip(`type ${name} with ${kindName(member)}`);
      }
      const key = member.name.text;
      if (key === undefined) {
        skip(`type ${name} with a computed key`);
      }
      const owner = `${name}.${key}`;
      let type = this.declaredFieldType(member.type, owner);
      const isOptional = member.questionToken !== undefined;
      if (isOptional) {
        type = `option:${type}`;
      }
      fieldTypes.set(key, { rust: localName(key), type });
    }
    this.defineStruct(name, fieldTypes, isExported, statement.pos);
    binding.struct = name;
    if (isExported) {
      this.exports[name] = { kind: 'struct-type', rust: name, struct: name };
    }
  }

  unionOfType(binding) {
    if (binding.struct !== null) {
      return binding.struct;
    }
    const { statement, members, tag, rust: name } = binding;
    const isExported = this.isExported(statement);
    const variants = new Map();
    const memberFields = [];
    for (let index = 0; index < members.length; index++) {
      const member = members[index];
      const text = tag.values[index];
      const variant = variantName(text);
      const isIdentifier = /^[A-Z][A-Za-z0-9]*$/.test(variant);
      if (!isIdentifier) {
        skip(`${name} has the tag '${text}', which names no variant`);
      }
      const structName = `${variant}${name}`;
      const fieldTypes = new Map();
      for (const property of member.members) {
        if (!ts.isPropertySignature(property)) {
          skip(`type ${name} with ${kindName(property)}`);
        }
        const key = property.name.text;
        if (key === undefined) {
          skip(`type ${name} with a computed key`);
        }
        if (key === tag.key) {
          continue;
        }
        const owner = `${structName}.${key}`;
        let type = this.declaredFieldType(property.type, owner);
        const isOptional = property.questionToken !== undefined;
        if (isOptional) {
          type = `option:${type}`;
        }
        fieldTypes.set(key, { rust: localName(key), type });
      }
      this.defineStruct(structName, fieldTypes, isExported, statement.pos);
      variants.set(text, { variant, struct: structName, binding: snake(variant) });
      memberFields.push(fieldTypes);
    }
    const shared = new Map();
    const [firstFields] = memberFields;
    for (const [key, field] of firstFields) {
      const isAlike = memberFields.every((fields) => fields.get(key)?.type === field.type);
      const isShared = isAlike && isSharedFieldType(field.type);
      if (!isShared) {
        continue;
      }
      shared.set(key, { rust: `${field.rust}()`, type: field.type, method: field.rust });
    }
    const union = { name, tagKey: tag.key, variants, shared, isExported, used: new Set() };
    this.unions.set(name, union);
    this.structs.set(name, shared);
    const item = { order: statement.pos };
    Object.defineProperty(item, 'code', { enumerable: true, get: () => this.unionCode(union) });
    this.items.push(item);
    binding.struct = name;
    if (isExported) {
      this.exports[name] = { kind: 'struct-type', rust: name, struct: name };
    }
    return name;
  }

  unionCode(union) {
    const { name, variants, shared, isExported } = union;
    const visibility = visibilityOf(isExported);
    const variantLines = [];
    for (const { variant, struct } of variants.values()) {
      variantLines.push(`    ${variant}(${struct}),`);
    }
    const enumCode = `${visibility}enum ${name} {\n${variantLines.join('\n')}\n}`;
    const methods = [];
    for (const field of shared.values()) {
      const arms = [];
      for (const { variant, binding } of variants.values()) {
        arms.push(`            ${name}::${variant}(${binding}) => ${binding}.${field.method},`);
      }
      const lines = [
        `    ${visibility}fn ${field.method}(&self) -> ${rustType(field.type)} {`,
        '        match self {',
        ...arms,
        '        }',
        '    }',
      ];
      methods.push(lines.join('\n'));
    }
    for (const { variant, struct, binding } of variants.values()) {
      const isTested = union.used.has(variant);
      const isWritten = isTested || isExported;
      if (!isWritten) {
        continue;
      }
      const lines = [
        `    ${visibility}fn as_${binding}(&self) -> Option<&${struct}> {`,
        '        match self {',
        `            ${name}::${variant}(${binding}) => Some(${binding}),`,
        '            _ => None,',
        '        }',
        '    }',
      ];
      methods.push(lines.join('\n'));
    }
    if (methods.length === 0) {
      return enumCode;
    }
    return `${enumCode}\n\nimpl ${name} {\n${methods.join('\n\n')}\n}`;
  }

  unionValue(union, node, owner) {
    if (!ts.isObjectLiteralExpression(node)) {
      skip(`${owner} is no object`);
    }
    let tagNode;
    for (const [key, valueNode] of this.objectEntries(node, owner)) {
      if (key === union.tagKey) {
        tagNode = unwrap(valueNode);
      }
    }
    const isText = tagNode !== undefined && ts.isStringLiteral(tagNode);
    if (!isText) {
      skip(`${owner} gives no text ${union.tagKey}`);
    }
    const member = union.variants.get(tagNode.text);
    if (member === undefined) {
      skip(`${owner} holds the ${union.tagKey} '${tagNode.text}', which ${union.name} lacks`);
    }
    const code = this.structValue(member.struct, node, owner, union.tagKey);
    return `${union.name}::${member.variant}(${code})`;
  }

  unionTest(node, context) {
    const isEquality = ts.isBinaryExpression(node) && node.operatorToken.kind === K.EqualsEqualsEqualsToken;
    if (!isEquality) {
      return null;
    }
    const tested = unwrap(node.left);
    const text = unwrap(node.right);
    const isTagRead = ts.isPropertyAccessExpression(tested) && ts.isIdentifier(tested.expression);
    const isText = ts.isStringLiteral(text);
    const isTagTest = isTagRead && isText;
    if (!isTagTest) {
      return null;
    }
    const object = this.expression(tested.expression, context);
    const isStruct = object.type.startsWith('struct:');
    if (!isStruct) {
      return null;
    }
    const union = this.unions.get(object.type.slice('struct:'.length));
    const isUnionTag = union !== undefined && union.tagKey === tested.name.text;
    if (!isUnionTag) {
      return null;
    }
    const member = union.variants.get(text.text);
    if (member === undefined) {
      skip(`${union.name} has no member of ${union.tagKey} '${text.text}'`);
    }
    union.used.add(member.variant);
    const call = value(`${this.parenthesised(object, 9)}.as_${member.binding}()`, `option:struct:${member.struct}`, 9, object.reads);
    return { name: tested.expression.text, call, struct: member.struct };
  }

  declaredFieldType(node, owner) {
    if (node === undefined) {
      skip(`${owner} has no type`);
    }
    if (isReadonlyType(node)) {
      return this.declaredFieldType(node.type, owner);
    }
    const nullable = nullableInner(node);
    if (nullable !== null) {
      const inner = this.declaredFieldType(nullable, owner);
      const isNested = inner.startsWith('option:');
      if (isNested) {
        skip(`${owner} has the type ${node.getText(this.source)}`);
      }
      return `option:${inner}`;
    }
    if (node.kind === K.StringKeyword) {
      return 'str';
    }
    if (node.kind === K.BooleanKeyword) {
      return 'bool';
    }
    if (node.kind === K.NumberKeyword) {
      const key = owner.slice(owner.lastIndexOf('.') + 1);
      return this.numberFieldType(key);
    }
    const isStringList = ts.isArrayTypeNode(node) && node.elementType.kind === K.StringKeyword;
    if (isStringList) {
      return 'array:str';
    }
    if (ts.isArrayTypeNode(node)) {
      const element = this.declaredFieldType(node.elementType, owner);
      const isNested = element.startsWith('array:') || element.startsWith('option:');
      if (isNested) {
        skip(`${owner} has the type ${node.getText(this.source)}`);
      }
      return `array:${element}`;
    }
    if (ts.isTupleTypeNode(node)) {
      return this.tupleFieldType(node, owner);
    }
    if (ts.isTypeLiteralNode(node)) {
      return `struct:${this.fieldInlineStruct(node, owner)}`;
    }
    const inlineEnum = this.inlineUnionEnum(node, owner);
    if (inlineEnum !== null) {
      return `enum:${inlineEnum.name}`;
    }
    const isNamed = ts.isTypeReferenceNode(node) && ts.isIdentifier(node.typeName);
    if (!isNamed) {
      skip(`${owner} has the type ${node.getText(this.source)}`);
    }
    const recordStruct = this.recordFieldStruct(node, owner);
    if (recordStruct !== null) {
      return `struct:${recordStruct}`;
    }
    const typeName = node.typeName.text;
    if (this.importsIconType(typeName)) {
      this.needsIconTypes = true;
      return 'Icon';
    }
    const binding = this.scope.get(typeName);
    const isObjectType = binding !== undefined && binding.kind === 'object-type';
    if (isObjectType) {
      const structName = this.structOfType(binding);
      return `struct:${structName}`;
    }
    const isObjectUnion = binding !== undefined && binding.kind === 'object-union';
    if (isObjectUnion) {
      const unionName = this.unionOfType(binding);
      return `struct:${unionName}`;
    }
    const enumType = this.enumTypeOf(typeName);
    if (enumType !== null) {
      return `enum:${enumType.name}`;
    }
    skip(`${owner} has the type ${typeName}`);
  }

  fieldInlineStruct(node, owner) {
    const known = this.inlineStructs.get(node);
    if (known !== undefined) {
      return known;
    }
    const dot = owner.lastIndexOf('.');
    const ownerName = owner.slice(0, dot);
    const field = owner.slice(dot + 1);
    const name = `${pascal(ownerName)}${singularPascal(field)}`;
    let statement = node;
    while (!ts.isSourceFile(statement.parent)) {
      statement = statement.parent;
    }
    const binding = { kind: 'object-type', statement, literal: node, rust: name, struct: null };
    this.inlineStructs.set(node, name);
    return this.structOfType(binding);
  }

  tupleFieldType(node, owner) {
    const hasLabels = node.elements.some(isMarkedTupleMember);
    const isEmpty = node.elements.length === 0;
    if (hasLabels || isEmpty) {
      skip(`${owner} has the type ${node.getText(this.source)}`);
    }
    const types = node.elements.map((element) => this.declaredFieldType(element, owner));
    const first = types[0];
    const isUniform = types.every((type) => type === first);
    const isNested = first.startsWith('array:') || first.startsWith('option:');
    if (!isUniform || isNested) {
      skip(`${owner} has the type ${node.getText(this.source)}`);
    }
    return `array:${first}`;
  }

  recordFieldStruct(node, owner) {
    const isRecord = node.typeName.text === 'Record';
    const hasTwoArguments = node.typeArguments?.length === 2;
    const isKeyedRecord = isRecord && hasTwoArguments;
    if (!isKeyedRecord) {
      return null;
    }
    const [keyNode, valueNode] = node.typeArguments;
    const enumType = this.declaredEnum(keyNode);
    if (enumType === null) {
      return null;
    }
    const dot = owner.lastIndexOf('.');
    const field = owner.slice(dot + 1);
    const name = `${owner.slice(0, dot)}${pascal(field)}`;
    let valueType = null;
    const holdsNumbers = valueNode.kind === K.NumberKeyword;
    if (holdsNumbers) {
      const objects = this.objectsUnderKey(field);
      valueType = this.recordNumberType(objects);
    } else {
      valueType = this.declaredFieldType(valueNode, `${name}.value`);
    }
    const isOptional = valueType.startsWith('option:');
    if (isOptional) {
      skip(`${owner} holds optional values`);
    }
    const fieldTypes = new Map();
    for (const [text, variant] of Object.entries(enumType.variants)) {
      fieldTypes.set(text, { rust: localName(variant), type: valueType, isRead: true });
    }
    const statement = topStatementOf(node);
    const isPublic = this.isExported(statement);
    this.defineStruct(name, fieldTypes, isPublic, statement.pos);
    this.recordStructs.set(name, { enumType, valueType });
    return name;
  }

  objectsUnderKey(key) {
    const objects = [];
    const visit = (node) => {
      const isEntry = isEntryOf(node, key);
      if (isEntry) {
        objects.push(unwrap(node.initializer));
      }
      ts.forEachChild(node, visit);
    };
    visit(this.source);
    return objects;
  }

  recordGetCode(name, fieldTypes, isPublic) {
    const { enumType, valueType } = this.recordStructs.get(name);
    const visibility = visibilityOf(isPublic);
    const isBorrowed = valueType.startsWith('struct:');
    let returnType = rustType(valueType);
    let borrow = '';
    if (isBorrowed) {
      returnType = `&${returnType}`;
      borrow = '&';
    }
    const arms = [];
    for (const [text, field] of fieldTypes) {
      const variant = enumType.variants[text];
      arms.push(`            ${enumType.name}::${variant} => ${borrow}self.${field.rust},`);
    }
    const lines = [
      `impl ${name} {`,
      `    ${visibility}fn get(&self, key: ${enumType.name}) -> ${returnType} {`,
      '        match key {',
      ...arms,
      '        }',
      '    }',
      '}',
    ];
    return lines.join('\n');
  }

  inlineUnionEnum(node, owner) {
    if (!ts.isUnionTypeNode(node)) {
      return null;
    }
    const values = this.unionTexts(node.types);
    if (values === null) {
      return null;
    }
    const wider = this.widerUnionEnum(values);
    if (wider !== null) {
      return wider;
    }
    let statement = node.parent;
    while (statement !== undefined && !ts.isTypeAliasDeclaration(statement)) {
      statement = statement.parent;
    }
    if (statement === undefined) {
      skip(`${owner} has a union of texts outside a type of the module`);
    }
    const dot = owner.lastIndexOf('.');
    const structName = owner.slice(0, dot);
    const key = owner.slice(dot + 1);
    const name = `${structName}${pascal(key)}`;
    const known = this.scope.get(name);
    if (known !== undefined) {
      const isSameUnion = known.kind === 'union-type' && known.values.join('|') === values.join('|');
      if (!isSameUnion) {
        skip(`${owner} names its union ${name}, which the module has`);
      }
      return this.enumOfType(known);
    }
    const binding = { kind: 'union-type', statement, rust: name, values, enumType: null };
    this.scope.set(name, binding);
    return this.enumOfType(binding);
  }

  widerUnionOfNode(node) {
    if (!ts.isUnionTypeNode(node)) {
      return null;
    }
    const texts = this.unionTexts(node.types);
    if (texts === null) {
      return null;
    }
    return this.widerUnionEnum(texts);
  }

  widerUnionEnum(values) {
    for (const binding of this.scope.names.values()) {
      const isDeclared = binding.kind === 'union-type' && ts.isTypeAliasDeclaration(binding.statement) && binding.statement.name.text === binding.rust;
      if (!isDeclared) {
        continue;
      }
      const holdsAll = values.every((text) => binding.values.includes(text));
      const isNarrower = holdsAll && values.length < binding.values.length;
      if (isNarrower) {
        return this.enumOfType(binding);
      }
    }
    for (const [name, module] of this.enumModules) {
      const enumType = this.enums.get(name);
      const texts = Object.keys(enumType.variants);
      const holdsAll = values.every((text) => texts.includes(text));
      const isNarrower = holdsAll && values.length < texts.length;
      if (isNarrower) {
        this.useItem(module, name);
        return enumType;
      }
    }
    return null;
  }

  numberFieldType(key) {
    let hasFraction = false;
    const noteNumber = (node) => {
      const number = this.numberLiteral(unwrap(node));
      const isFloat = number !== null && number.type === 'f64';
      if (isFloat) {
        hasFraction = true;
      }
    };
    const visit = (node) => {
      const isEntry = isEntryOf(node, key);
      if (isEntry) {
        const valueNode = unwrap(node.initializer);
        noteNumber(valueNode);
        if (ts.isArrayLiteralExpression(valueNode)) {
          valueNode.elements.forEach(noteNumber);
        }
      }
      ts.forEachChild(node, visit);
    };
    visit(this.source);
    if (hasFraction) {
      return 'f64';
    }
    const isCount = this.passesAsCount(key);
    if (isCount) {
      return 'usize';
    }
    const isStep = this.passesAsCount(key, 'u32');
    if (isStep) {
      return 'u32';
    }
    return 'i32';
  }

  passesAsCount(key, number = 'usize') {
    let found = false;
    const visit = (node) => {
      if (ts.isJsxAttribute(node)) {
        const isCountProp = this.isCountProp(node, number);
        const readsKey = attributeReads(node, key);
        if (isCountProp && readsKey) {
          found = true;
        }
      }
      ts.forEachChild(node, visit);
    };
    visit(this.source);
    return found;
  }

  indexesConstantList(name) {
    let found = false;
    const visit = (node) => {
      const isAccess = ts.isElementAccessExpression(node);
      if (isAccess) {
        const index = unwrap(node.argumentExpression);
        const target = unwrap(node.expression);
        const isNamedIndex = ts.isIdentifier(index) && index.text === name;
        const isNamedTarget = ts.isIdentifier(target);
        const binding = isNamedTarget ? this.scope.get(target.text) : undefined;
        const isConstantList = binding !== undefined && binding.kind === 'const' && binding.type.startsWith('array:');
        if (isNamedIndex && isConstantList) {
          found = true;
        }
      }
      ts.forEachChild(node, visit);
    };
    visit(this.source);
    return found;
  }

  isCountProp(attribute, number = 'usize') {
    const opening = attribute.parent.parent;
    const hasNamedTag = ts.isIdentifier(opening.tagName);
    if (!hasNamedTag) {
      return false;
    }
    const binding = this.scope.get(opening.tagName.text);
    const isPart = binding !== undefined && binding.kind === 'component';
    if (!isPart) {
      return false;
    }
    const prop = binding.props[attribute.name.getText(this.source)];
    if (prop === undefined) {
      return false;
    }
    return prop.number === number;
  }

  importsIconType(name) {
    for (const statement of this.source.statements) {
      const isIconsImport =
        ts.isImportDeclaration(statement) && statement.moduleSpecifier.text === '@/registry/ndeko/lib/icons';
      if (!isIconsImport) {
        continue;
      }
      const bindings = statement.importClause?.namedBindings;
      const elements = bindings?.elements ?? [];
      for (const element of elements) {
        const exported = (element.propertyName ?? element.name).text;
        const isIconType = exported === 'Icon' && element.name.text === name;
        if (isIconType) {
          return true;
        }
      }
    }
    return false;
  }

  defineStruct(name, fieldTypes, isPublic, order) {
    const binding = this.scope.get(name);
    const isOwnType = binding !== undefined && binding.kind === 'object-type';
    const isTaken = this.structs.has(name) || (binding !== undefined && !isOwnType);
    if (isTaken) {
      skip(`struct name ${name} is taken`);
    }
    this.structs.set(name, fieldTypes);
    if (!isPublic) {
      this.privateStructs.add(name);
    }
    this.items.push({ order, struct: { name, fieldTypes, isPublic } });
  }

  dropsField(structName, field) {
    const isOwn = this.privateStructs.has(structName);
    const isUnread = field.isRead !== true;
    return this.isLeptos && isOwn && isUnread;
  }

  fieldInit(structName, key, text) {
    const isOwn = this.privateStructs.has(structName);
    const mayDrop = this.isLeptos && isOwn;
    if (!mayDrop) {
      return text;
    }
    return `${FIELD_OPEN}${structName}${FIELD_KEY}${key}${FIELD_TEXT}${text}${FIELD_CLOSE}`;
  }

  resolveFieldInits(text) {
    let resolved = text;
    for (;;) {
      const next = resolved.replace(FIELD_INIT_PATTERN, (match, structName, key, init, separator) => {
        const field = this.structs.get(structName).get(key);
        const isDropped = this.dropsField(structName, field);
        if (isDropped) {
          return '';
        }
        return `${init}${separator ?? ''}`;
      });
      if (next === resolved) {
        return resolved;
      }
      resolved = next;
    }
  }

  structCode(name, fieldTypes, isPublic) {
    const visibility = visibilityOf(isPublic);
    const lines = [];
    for (const [key, field] of fieldTypes) {
      const isDropped = this.dropsField(name, field);
      if (isDropped) {
        continue;
      }
      lines.push(`    ${visibility}${field.rust}: ${rustType(field.type)},`);
    }
    let derive = '';
    const isCopied = this.copiedStructs.has(name);
    if (isCopied) {
      derive = '#[derive(Clone, Copy)]\n';
    }
    const isStateCopy = this.isStateCopy(name);
    if (isStateCopy) {
      derive = '#[derive(Clone, Copy, PartialEq)]\n';
    }
    const isState = this.stateStructs.has(name);
    if (isState) {
      derive = '#[derive(Clone, PartialEq)]\n';
    }
    return `${derive}${visibility}struct ${name} {\n${lines.join('\n')}\n}`;
  }

  typeOf(node, owner) {
    if (node === undefined) {
      skip(`${owner} has no type`);
    }
    if (isReadonlyType(node)) {
      return this.typeOf(node.type, owner);
    }
    if (node.kind === K.StringKeyword) {
      return { type: 'str', rust: '&str' };
    }
    if (node.kind === K.NumberKeyword) {
      return { type: 'i32', rust: 'i32' };
    }
    if (node.kind === K.BooleanKeyword) {
      return { type: 'bool', rust: 'bool' };
    }
    const isNullableBool = this.isNullableBool(node);
    if (isNullableBool) {
      return { type: 'bool', rust: 'bool' };
    }
    if (ts.isTypeReferenceNode(node) && ts.isIdentifier(node.typeName)) {
      const binding = this.scope.get(node.typeName.text);
      const isDomText = binding === undefined && DOM_TEXT_TYPES.has(node.typeName.text);
      if (isDomText) {
        return { type: 'str', rust: rustType('str') };
      }
      const isMotionType = binding !== undefined && binding.kind === 'motion-type';
      if (isMotionType) {
        const rust = motionTypeOf(binding.name);
        return { type: rust, rust };
      }
      const isAlias = binding !== undefined && binding.kind === 'type';
      if (isAlias) {
        return { type: binding.type, rust: binding.alias };
      }
      const actionName = this.actionEnumOf(binding);
      if (actionName !== null) {
        return { type: `action:${actionName}`, rust: actionName };
      }
      const stateName = this.stateStructOf(node);
      if (stateName !== null) {
        return { type: `state:${stateName}`, rust: stateName };
      }
      const enumType = this.declaredEnum(node);
      if (enumType !== null) {
        return { type: `enum:${enumType.name}`, rust: enumType.name };
      }
      const structName = this.namedStruct(node);
      const isValue = structName !== null && this.isStateCopy(structName);
      if (isValue) {
        return { type: `struct:${structName}`, rust: structName };
      }
      if (structName !== null) {
        return { type: `struct:${structName}`, rust: `&'static ${structName}` };
      }
    }
    const field = this.indexedFieldType(node);
    if (field !== null) {
      return field;
    }
    const wider = this.widerUnionOfNode(node);
    if (wider !== null) {
      return { type: `enum:${wider.name}`, rust: wider.name };
    }
    if (ts.isArrayTypeNode(node)) {
      const step = this.scriptStepOf(node);
      if (step !== null) {
        return { type: `steps:${step.rust}`, rust: `Vec<${step.rust}>` };
      }
      const elementStruct = this.namedStruct(node.elementType);
      if (elementStruct !== null) {
        return { type: `array:struct:${elementStruct}`, rust: `&'static [${elementStruct}]` };
      }
      const isTextList = node.elementType.kind === K.StringKeyword;
      if (isTextList) {
        return { type: 'array:str', rust: "&'static [&'static str]" };
      }
      const elementEnum = this.declaredEnum(node.elementType);
      if (elementEnum !== null) {
        return { type: `array:enum:${elementEnum.name}`, rust: `&'static [${elementEnum.name}]` };
      }
    }
    skip(`${owner} has the type ${node.getText(this.source)}`);
  }

  callbackProp(node, name, key) {
    const isFunction = node !== undefined && ts.isFunctionTypeNode(node);
    if (!isFunction) {
      return null;
    }
    const returnsNothing = node.type.kind === K.VoidKeyword;
    if (!returnsNothing) {
      skip(`the prop ${name} returns a value`);
    }
    const isOneOrNone = node.parameters.length <= 1;
    if (!isOneOrNone) {
      skip(`the prop ${name} hands over more than one value`);
    }
    let param = null;
    let type = 'callback:';
    let inner = '()';
    const [parameter] = node.parameters;
    if (parameter !== undefined) {
      param = this.typeOf(parameter.type, `the value the prop ${name} hands over`);
      const isOwnedText = param.type === 'str' && this.ownedTextProps.has(key);
      if (isOwnedText) {
        param = { type: 'String', rust: 'String' };
      }
      type = `callback:${param.type}`;
      inner = rustType(param.type);
    }
    let spelled = `Callback<${inner}>`;
    if (!this.isLeptos) {
      spelled = `EventHandler<${inner}>`;
    }
    return { name, isClass: false, rust: localName(name), type, spelled, isReactive: false, isCallback: true, param };
  }

  callbackPropCall(binding, args, context) {
    markCapturedUsed(binding);
    let expected = 0;
    if (binding.param !== null) {
      expected = 1;
    }
    if (args.length !== expected) {
      skip(`${binding.rust} called with ${args.length} arguments`);
    }
    let argument = '()';
    const reads = [];
    if (binding.param !== null) {
      const item = this.expression(args[0], context);
      reads.push(...item.reads);
      const isOwnedText = item.type === 'String' && binding.param.type === 'str' && binding.component !== undefined;
      if (isOwnedText) {
        throw new OwnedTextProp(binding.component, binding.name);
      }
      argument = this.convert(item, binding.param.type, binding.rust);
    }
    let method = 'call';
    if (this.isLeptos) {
      method = 'run';
    }
    return value(`${binding.rust}.${method}(${argument})`, 'unit', 9, reads);
  }

  callbackPropHandler(binding, name, valueType) {
    markCapturedUsed(binding);
    let method = 'call';
    if (this.isLeptos) {
      method = 'run';
    }
    if (binding.param === null) {
      return value(`move |_| ${binding.rust}.${method}(())`, 'handler', 0);
    }
    if (valueType !== binding.param.type) {
      skip(`event ${name} gives ${valueType} to ${binding.rust}`);
    }
    return value(`move |value: ${rustType(valueType)}| ${binding.rust}.${method}(value)`, 'handler', 0);
  }

  propTypeOf(node, name) {
    const owner = `the prop ${name}`;
    const inner = nullableInner(node);
    const isNullableBool = this.isNullableBool(node);
    const isOther = inner === null || isNullableBool;
    if (isOther) {
      return this.typeOf(node, owner);
    }
    const isText = inner.kind === K.StringKeyword;
    if (isText) {
      return { type: 'option:String', rust: 'Option<String>' };
    }
    const typed = this.typeOf(inner, owner);
    const isEnum = typed.type.startsWith('enum:');
    if (!isEnum) {
      skip(`${owner} has the type ${node.getText(this.source)}`);
    }
    return { type: `option:${typed.type}`, rust: `Option<${typed.rust}>` };
  }

  indexedFieldType(node) {
    if (!ts.isIndexedAccessTypeNode(node)) {
      return null;
    }
    const index = node.indexType;
    const isTextIndex = ts.isLiteralTypeNode(index) && ts.isStringLiteral(index.literal);
    if (!isTextIndex) {
      return null;
    }
    const structName = this.namedStruct(node.objectType);
    if (structName === null) {
      return null;
    }
    const fields = this.structs.get(structName);
    const field = fields?.get(index.literal.text);
    if (field === undefined) {
      return null;
    }
    return { type: field.type, rust: rustType(field.type) };
  }

  isNullableBool(node) {
    if (!ts.isUnionTypeNode(node)) {
      return false;
    }
    if (node.types.length !== 2) {
      return false;
    }
    const [first, second] = node.types;
    const startsWithBool = first.kind === K.BooleanKeyword;
    const isNull = ts.isLiteralTypeNode(second) && second.literal.kind === K.NullKeyword;
    return startsWithBool && isNull;
  }

  namedStruct(node) {
    const isNamed = ts.isTypeReferenceNode(node) && ts.isIdentifier(node.typeName);
    if (!isNamed) {
      return null;
    }
    const binding = this.scope.get(node.typeName.text);
    if (binding === undefined) {
      return null;
    }
    if (binding.kind === 'object-type') {
      return this.structOfType(binding);
    }
    if (binding.kind === 'struct-type') {
      this.useItem(binding.row.path, binding.struct);
      return binding.struct;
    }
    return null;
  }

  collectVariables(statement) {
    const isConst = (statement.declarationList.flags & ts.NodeFlags.Const) !== 0;
    if (!isConst) {
      skip('module variable that is not const');
    }
    const isExported = this.isExported(statement);
    const allowsExports = this.kind !== 'component';
    if (isExported && !allowsExports) {
      skip('exports a constant');
    }
    for (const declaration of statement.declarationList.declarations) {
      this.collectConstant(declaration, statement.pos, isExported);
    }
  }

  stepTypeOf(typeNode) {
    const isNamed = typeNode !== undefined && ts.isTypeReferenceNode(typeNode) && ts.isIdentifier(typeNode.typeName);
    if (!isNamed) {
      return null;
    }
    const binding = this.scope.get(typeNode.typeName.text);
    const isStep = binding !== undefined && binding.kind === 'step-type';
    if (!isStep) {
      return null;
    }
    if (binding.state !== null) {
      return binding;
    }
    const [stateNode, actionNode] = binding.args;
    const state = this.stateStructOf(stateNode);
    if (state === null) {
      skip(`${binding.rust} steps through ${stateNode.getText(this.source)}, which is no state`);
    }
    const action = this.typeOf(actionNode, `${binding.rust}'s action`);
    const isAction = action.type.startsWith('action:');
    if (!isAction) {
      skip(`${binding.rust} plays ${actionNode.getText(this.source)}, which is no action`);
    }
    binding.state = state;
    binding.action = action.type.slice('action:'.length);
    this.useItem(SESSION_PATH, 'SessionStep');
    const visibility = visibilityOf(this.isExported(binding.statement));
    this.items.push({ order: binding.statement.pos, code: `${visibility}type ${binding.rust} = SessionStep<${state}, ${binding.action}>;` });
    return binding;
  }

  scriptStepOf(typeNode) {
    let list = typeNode;
    const isReadonly = list !== undefined && ts.isTypeOperatorNode(list) && list.operator === K.ReadonlyKeyword;
    if (isReadonly) {
      list = list.type;
    }
    const isList = list !== undefined && ts.isArrayTypeNode(list);
    if (!isList) {
      return null;
    }
    return this.stepTypeOf(list.elementType);
  }

  collectScript(name, step, node, order, isExported) {
    if (!ts.isArrayLiteralExpression(node)) {
      skip(`${name} is no list of steps`);
    }
    const rust = snake(name.toLowerCase());
    const context = { scope: this.scope, mode: 'function', frame: new Frame(), returns: [], isTop: true };
    const steps = this.stepsList(node, step, context, '    ');
    const type = `steps:${step.rust}`;
    const binding = { kind: 'state-fn', rust, type };
    this.scope.set(name, binding);
    const visibility = visibilityOf(isExported);
    this.items.push({ order, code: `${visibility}fn ${rust}() -> Vec<${step.rust}> {\n    ${steps.code}\n}` });
    this.exportConstant(name, binding, isExported);
  }

  stepsList(node, step, context, indent) {
    const parts = [];
    const reads = [];
    let run = [];
    const closeRun = () => {
      const hasRun = run.length > 0;
      if (!hasRun) {
        return;
      }
      const lines = run.map((code) => `${indent}    ${code},`);
      parts.push(`vec![\n${lines.join('\n')}\n${indent}]`);
      run = [];
    };
    for (const element of node.elements) {
      if (ts.isSpreadElement(element)) {
        closeRun();
        const spread = this.expression(element.expression, context);
        const isSteps = spread.type === `steps:${step.rust}`;
        if (!isSteps) {
          skip(`a list of ${step.rust} spreads a ${spread.type}`);
        }
        reads.push(...spread.reads);
        parts.push(spread.code);
        continue;
      }
      run.push(this.scriptStep(element, step, context));
    }
    closeRun();
    const type = `steps:${step.rust}`;
    const isOne = parts.length === 1;
    if (isOne) {
      return value(parts[0], type, 9, [...new Set(reads)]);
    }
    const isEmpty = parts.length === 0;
    if (isEmpty) {
      return value('Vec::new()', type, 9, []);
    }
    return value(`[${parts.join(', ')}].concat()`, type, 9, [...new Set(reads)]);
  }

  stepsOf(node, step, context) {
    if (ts.isArrayLiteralExpression(node)) {
      return this.stepsList(node, step, context, '    ');
    }
    const isCall = ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression);
    const isMap = isCall && node.expression.name.text === 'map' && node.arguments.length === 1;
    if (!isMap) {
      return null;
    }
    const arrow = unwrap(node.arguments[0]);
    const isArrow = ts.isArrowFunction(arrow) && !ts.isBlock(arrow.body);
    if (!isArrow) {
      return null;
    }
    const list = this.expression(node.expression.expression, context);
    const isTexts = list.type === 'vec:String';
    if (!isTexts) {
      skip(`steps mapped from a ${list.type}`);
    }
    const names = arrow.parameters.map((parameter) => parameter.name);
    const areNamed = names.every((name) => ts.isIdentifier(name));
    if (!areNamed) {
      skip('steps mapped with a pattern');
    }
    const scope = new Scope(context.scope);
    const [entry, index] = names;
    const entryRust = localName(entry.text);
    scope.set(entry.text, { kind: 'local', rust: entryRust, type: 'String' });
    let closure = `|${entryRust}|`;
    let iterator = `${this.parenthesised(list, 9)}.into_iter()`;
    if (index !== undefined) {
      const indexRust = localName(index.text);
      scope.set(index.text, { kind: 'local', rust: indexRust, type: 'usize' });
      closure = `|(${indexRust}, ${entryRust})|`;
      iterator = `${iterator}.enumerate()`;
    }
    const code = this.scriptStep(arrow.body, step, { ...context, scope });
    return value(`${iterator}.map(${closure} ${code}).collect()`, `steps:${step.rust}`, 9, list.reads);
  }

  scriptStep(node, step, context) {
    const inner = unwrap(node);
    if (!ts.isObjectLiteralExpression(inner)) {
      skip(`a step of ${step.rust} written as ${kindName(inner)}`);
    }
    let after = null;
    let action = null;
    const calls = [];
    for (const property of inner.properties) {
      const isAssigned = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      if (!isAssigned) {
        skip(`a step of ${step.rust} with ${kindName(property)}`);
      }
      const key = property.name.text;
      const valueNode = unwrap(property.initializer);
      if (key === 'after') {
        after = this.stepDelay(valueNode, context);
        continue;
      }
      if (key === 'action') {
        action = this.actionValue(valueNode, step.action, context).code;
        continue;
      }
      if (key === 'by') {
        const by = textLiteralOf(valueNode);
        if (by === null) {
          skip(`${step.rust}.by holds no text`);
        }
        const isAgent = by === 'agent';
        if (!isAgent) {
          this.useItem(SESSION_PATH, 'StepBy');
          calls.push(`.by(StepBy::${variantName(by)})`);
        }
        continue;
      }
      if (key === 'press') {
        const press = textLiteralOf(valueNode);
        if (press === null) {
          skip(`${step.rust}.press holds no text`);
        }
        calls.push(`.press(${rustString(press)})`);
        continue;
      }
      if (key === 'isAnswered') {
        calls.push(`.answered_when(${this.stateTest(valueNode, step)})`);
        continue;
      }
      skip(`${step.rust} with the field ${key}`);
    }
    const isWhole = after !== null && action !== null;
    if (!isWhole) {
      skip(`a step of ${step.rust} without its delay or its action`);
    }
    return `SessionStep::new(${after}, ${action})${calls.join('')}`;
  }

  stepDelay(node, context) {
    const isNumber = ts.isNumericLiteral(node);
    if (isNumber) {
      const digits = node.text.replaceAll('_', '');
      const isWhole = /^[0-9]+$/.test(digits);
      if (isWhole) {
        return `${digits}.0`;
      }
      return digits;
    }
    const item = this.expression(node, context);
    return this.convert(item, 'f64', 'a step delay');
  }

  stateTest(node, step) {
    if (!ts.isIdentifier(node)) {
      skip(`${step.rust}.isAnswered holds ${kindName(node)}`);
    }
    const binding = this.scope.get(node.text);
    const isFunction = binding !== undefined && binding.kind === 'fn';
    if (!isFunction) {
      skip(`${step.rust}.isAnswered names ${node.text}, which is no function`);
    }
    this.translateFunction(binding);
    return binding.rust;
  }

  actionValue(node, enumName, context) {
    const inner = unwrap(node);
    if (!ts.isObjectLiteralExpression(inner)) {
      const item = this.expression(inner, context);
      const code = this.convert(item, `action:${enumName}`, `an action of ${enumName}`);
      return value(code, `action:${enumName}`, 9, item.reads);
    }
    const variants = this.actionVariants(enumName);
    let text = null;
    const written = new Map();
    for (const property of inner.properties) {
      let key = null;
      let valueNode = null;
      if (ts.isPropertyAssignment(property) && ts.isIdentifier(property.name)) {
        key = property.name.text;
        valueNode = property.initializer;
      }
      if (ts.isShorthandPropertyAssignment(property)) {
        key = property.name.text;
        valueNode = property.name;
      }
      if (key === null) {
        skip(`an action of ${enumName} written with ${kindName(property)}`);
      }
      if (key === 'type') {
        text = textLiteralOf(unwrap(valueNode));
        continue;
      }
      written.set(key, valueNode);
    }
    if (text === null) {
      skip(`an action of ${enumName} without a written type`);
    }
    const variant = variants.get(text);
    if (variant === undefined) {
      skip(`${enumName} has no type '${text}'`);
    }
    const parts = [];
    const reads = [];
    for (const [key, field] of variant.fields) {
      const valueNode = written.get(key);
      if (valueNode === undefined) {
        const isOptional = field.type.startsWith('option:');
        if (!isOptional) {
          skip(`an action '${text}' without ${key}`);
        }
        parts.push(`${field.rust}: None`);
        continue;
      }
      const item = this.stateFieldValue(field.type, valueNode, `${enumName}.${key}`, context);
      reads.push(...item.reads);
      const isShorthand = item.code === field.rust;
      if (isShorthand) {
        parts.push(field.rust);
        continue;
      }
      parts.push(`${field.rust}: ${item.code}`);
    }
    for (const key of written.keys()) {
      const isField = variant.fields.has(key);
      if (!isField) {
        skip(`an action '${text}' with ${key}, which ${enumName} lacks`);
      }
    }
    const hasFields = parts.length > 0;
    if (!hasFields) {
      return value(`${enumName}::${variant.variant}`, `action:${enumName}`, 9, []);
    }
    return value(`${enumName}::${variant.variant} { ${parts.join(', ')} }`, `action:${enumName}`, 9, [...new Set(reads)]);
  }

  collectStateConstant(name, stateName, node, order, isExported) {
    const rust = snake(name.toLowerCase());
    const type = `state:${stateName}`;
    const context = { scope: this.scope, mode: 'function', frame: new Frame(), returns: [], isTop: true };
    const built = this.stateObjectOf(node, stateName, context);
    if (built === null) {
      skip(`${name} holds something else than a ${stateName}`);
    }
    const binding = { kind: 'state-fn', rust, type };
    this.scope.set(name, binding);
    const visibility = visibilityOf(isExported);
    this.items.push({ order, code: `${visibility}fn ${rust}() -> ${stateName} {\n    ${built.code}\n}` });
    this.exportConstant(name, binding, isExported);
  }

  exportConstant(name, binding, isExported) {
    if (isExported) {
      this.exports[name] = binding;
    }
  }

  collectConstant(declaration, order, isExported = false) {
    if (!ts.isIdentifier(declaration.name)) {
      skip('module constant with a pattern');
    }
    const name = declaration.name.text;
    const initializer = declaration.initializer;
    if (initializer === undefined) {
      skip(`module constant ${name} without a value`);
    }
    const inner = unwrap(initializer);
    const rust = screaming(name);
    const isTypedFormatOptions = isNumberFormatOptionsType(declaration.type);
    const isFormatOptions = isTypedFormatOptions || isUntypedNumberFormatOptions(inner);
    if (isFormatOptions) {
      if (isExported) {
        skip(`exports the number format options ${name}`);
      }
      const fields = this.numberFormatFields(inner, name);
      this.scope.set(name, { kind: 'number-format-options', rust, name, fields });
      return;
    }
    const style = this.styleConstantOf(declaration, inner);
    if (style !== null) {
      const binding = { kind: 'const', rust, type: 'str', literal: style };
      this.scope.set(name, binding);
      this.dropFoldedTexts(inner);
      const visibility = visibilityOf(isExported);
      this.items.push({ order, code: `${visibility}const ${rust}: &str = ${rustString(style)};` });
      this.exportConstant(name, binding, isExported);
      return;
    }
    const stateName = this.stateStructOf(declaration.type);
    if (stateName !== null) {
      this.collectStateConstant(name, stateName, inner, order, isExported);
      return;
    }
    const isSessionConfig = isSessionConfigNode(inner) && !isExported;
    if (isSessionConfig) {
      this.scope.set(name, { kind: 'session-config', node: inner });
      return;
    }
    const scriptStep = this.scriptStepOf(declaration.type);
    if (scriptStep !== null) {
      this.collectScript(name, scriptStep, inner, order, isExported);
      return;
    }
    const declaredEnum = this.declaredEnum(declaration.type);
    if (declaredEnum !== null) {
      const type = `enum:${declaredEnum.name}`;
      const code = this.enumValue(type, inner, name);
      const binding = { kind: 'const', rust, type };
      this.scope.set(name, binding);
      const visibility = visibilityOf(isExported);
      this.items.push({ order, code: `${visibility}const ${rust}: ${declaredEnum.name} = ${code};` });
      this.exportConstant(name, binding, isExported);
      return;
    }
    const motionType = this.motionTypeName(declaration.type);
    if (motionType !== null) {
      const isPresence = motionType === 'PresenceProps';
      if (isPresence) {
        this.collectPresenceProps(name, rust, inner, order, isExported);
        return;
      }
      this.collectMotionConstant(name, rust, motionType, inner, order, isExported);
      return;
    }
    const viewRecord = this.viewRecordOf(declaration, inner, order);
    if (viewRecord !== null) {
      if (isExported) {
        skip(`exports the record ${name}`);
      }
      this.scope.set(name, viewRecord);
      return;
    }
    const numberFormat = this.numberFormatOf(inner, name);
    if (numberFormat !== null) {
      if (isExported) {
        skip(`exports the number format ${name}`);
      }
      this.scope.set(name, numberFormat);
      return;
    }
    const charsSource = this.charsSource(inner);
    if (charsSource !== null) {
      this.scope.set(name, { kind: 'chars', source: charsSource });
      return;
    }
    const values = this.indexValuesOf(inner);
    if (values !== null) {
      this.collectCounts(name, rust, values, order, isExported);
      return;
    }
    const builtRows = this.builtRowsOf(inner);
    if (builtRows !== null) {
      this.collectStructArray(name, rust, builtRows, order, isExported);
      return;
    }
    const words = this.splitTextOf(inner);
    if (words !== null) {
      this.collectTexts(name, rust, words, order, isExported);
      return;
    }
    const mappedCounts = this.mappedCountsOf(inner);
    const isMappedCounts = mappedCounts !== null && !isExported;
    if (isMappedCounts) {
      const count = mappedCounts.length;
      const counts = mappedCounts.map(String);
      this.scope.set(name, { kind: 'const', rust, type: 'array:usize', length: count, values: mappedCounts });
      this.items.push({ order, code: `const ${rust}: [usize; ${count}] = [${counts.join(', ')}];` });
      this.dropWrittenOutConstants(inner);
      return;
    }
    const curve = this.curveConstantOf(inner, declaration.type, name);
    if (curve !== null) {
      this.useCrate('motion::CubicBezier');
      const binding = { kind: 'const', rust, type: 'CubicBezier' };
      this.scope.set(name, binding);
      const visibility = visibilityOf(isExported);
      this.items.push({ order, code: `${visibility}const ${rust}: CubicBezier = ${curve};` });
      this.exportConstant(name, binding, isExported);
      return;
    }
    if (ts.isArrayLiteralExpression(inner)) {
      this.collectArray(name, rust, inner, order, declaration.type, isExported);
      return;
    }
    const structRecord = this.structRecordOf(declaration, inner, order);
    if (structRecord !== null) {
      this.scope.set(name, structRecord);
      if (isExported) {
        structRecord.isExported = true;
        this.structRecordFunction(structRecord);
        this.exports[name] = structRecord;
      }
      return;
    }
    const partLabels = this.partLabelsOf(inner, declaration.type);
    if (partLabels !== null) {
      this.scope.set(name, partLabels);
      return;
    }
    const textRecord = this.textRecordOf(inner, declaration.type, isExported, name);
    if (textRecord !== null) {
      this.scope.set(name, textRecord);
      return;
    }
    if (ts.isObjectLiteralExpression(inner)) {
      this.collectObject(name, rust, inner, order, declaration.type, isExported);
      return;
    }
    const pattern = this.textPatternOf(inner, name, isExported);
    if (pattern !== null) {
      this.scope.set(name, pattern);
      return;
    }
    const row = this.constantRowOf(inner);
    if (row !== null) {
      this.useConstant(row.binding);
      const binding = { kind: 'const', rust, type: row.type, struct: row.struct, isRef: true };
      this.scope.set(name, binding);
      const visibility = visibilityOf(isExported);
      this.items.push({ order, code: `${visibility}const ${rust}: &${row.struct} = &${row.code};` });
      this.exportConstant(name, binding, isExported);
      return;
    }
    let constant = this.literalConstant(inner);
    const isWorkedOut = ts.isCallExpression(inner) || ts.isTemplateExpression(inner);
    const isComputed = constant === null && isWorkedOut;
    if (isComputed) {
      this.collectComputedConstant(name, declaration, order, isExported);
      return;
    }
    if (constant === null) {
      skip(`module constant ${name}: ${kindName(inner)}`);
    }
    const isDelay = constant.type === 'i32' && this.isTimerDelay(name);
    const isWorkedOutDelay = isDelay && constant.isArithmetic === true;
    if (isWorkedOutDelay) {
      constant = this.constantArithmetic(inner, 'u64');
    }
    if (isDelay) {
      constant.type = 'u64';
    }
    const binding = { kind: 'const', rust, type: constant.type, literal: constant.literal, number: constant.number };
    this.scope.set(name, binding);
    const typeText = constType(constant.type);
    const visibility = visibilityOf(isExported);
    this.items.push({ order, code: `${visibility}const ${rust}: ${typeText} = ${constant.code};` });
    this.exportConstant(name, binding, isExported);
  }

  styleConstantOf(declaration, inner) {
    const typeNode = declaredOrCastType(declaration);
    const isStyle = isStyleType(typeNode);
    if (!isStyle) {
      return null;
    }
    if (!ts.isObjectLiteralExpression(inner)) {
      return null;
    }
    const declarations = [];
    for (const property of inner.properties) {
      if (!ts.isPropertyAssignment(property)) {
        return null;
      }
      const key = property.name.text;
      if (key === undefined) {
        return null;
      }
      const valueNode = unwrap(property.initializer);
      let text = literalStyleDeclaration(key, valueNode);
      if (text === null) {
        text = this.constantStyleDeclaration(key, valueNode);
      }
      if (text === null) {
        return null;
      }
      declarations.push(text);
    }
    return declarations.join(';');
  }

  constantStyleDeclaration(key, node) {
    const constant = this.literalConstant(node);
    if (constant === null) {
      return null;
    }
    const cssName = cssProperty(key);
    const isText = constant.type === 'str' && constant.literal !== undefined;
    if (isText) {
      return `${cssName}:${constant.literal}`;
    }
    const isKnownNumber = isNumber(constant.type) && typeof constant.number === 'number';
    if (!isKnownNumber) {
      return null;
    }
    let unit = '';
    const takesUnit = takesPixels(key) && constant.number !== 0;
    if (takesUnit) {
      unit = 'px';
    }
    return `${cssName}:${constant.number}${unit}`;
  }

  collectComputedConstant(name, declaration, order, isExported) {
    const returned = ts.factory.createReturnStatement(declaration.initializer);
    const body = ts.factory.createBlock([returned]);
    const node = { parameters: [], body, type: declaration.type };
    const rust = localName(name);
    const computer = { kind: 'fn', rust, node, translated: false, glyph: null, isExported };
    this.items.push({ order, binding: computer });
    const binding = { kind: 'computed', computer };
    this.scope.set(name, binding);
    if (isExported) {
      this.exportedFunctions.push(computer);
    }
    this.exportConstant(name, binding, isExported);
  }

  motionTypeName(typeNode) {
    if (typeNode === undefined) {
      return null;
    }
    const isNamed = ts.isTypeReferenceNode(typeNode) && ts.isIdentifier(typeNode.typeName);
    if (!isNamed) {
      return null;
    }
    const binding = this.scope.get(typeNode.typeName.text);
    const isMotionType = binding !== undefined && binding.kind === 'motion-type';
    if (!isMotionType) {
      return null;
    }
    return binding.name;
  }

  collectMotionConstant(name, rust, motionType, node, order, isExported) {
    if (!ts.isObjectLiteralExpression(node)) {
      skip(`motion constant ${name} that is not an object`);
    }
    const visibility = visibilityOf(isExported);
    if (motionType === 'Transition') {
      const spread = this.spreadTransition(node, name);
      if (spread !== null) {
        if (isExported) {
          skip(`exports the spread motion constant ${name}`);
        }
        this.collectSpreadTransition(name, rust, spread, order);
        return;
      }
      const transition = this.motionTransition(node, name);
      this.useCrate('motion::Transition');
      const binding = { kind: 'const', rust, type: 'Transition', delay: transition.delay };
      this.scope.set(name, binding);
      this.items.push({ order, code: `${visibility}const ${rust}: Transition = ${transition.code};` });
      this.exportConstant(name, binding, isExported);
      return;
    }
    const code = this.presenceMotionOf(node, name);
    const binding = { kind: 'const', rust, type: 'PresenceMotion' };
    this.scope.set(name, binding);
    this.items.push({ order, code: `${visibility}const ${rust}: PresenceMotion = ${code};` });
    this.exportConstant(name, binding, isExported);
  }

  motionTransition(node, owner) {
    const fields = new Map();
    for (const property of node.properties) {
      const isPlain = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      if (!isPlain) {
        skip(`${owner} has a member that is not a plain property`);
      }
      fields.set(property.name.text, unwrap(property.initializer));
    }
    let delay = '0.0';
    const delayNode = fields.get('delay');
    if (delayNode !== undefined) {
      delay = this.motionNumber(delayNode, owner);
    }
    const typeNode = fields.get('type');
    const isSpring = typeNode !== undefined && ts.isStringLiteral(typeNode) && typeNode.text === 'spring';
    const durationNode = fields.get('duration');
    if (durationNode === undefined) {
      skip(`${owner} has no duration`);
    }
    const duration = this.motionNumber(durationNode, owner);
    const known = new Set(['delay', 'type', 'duration', 'bounce', 'ease']);
    for (const key of fields.keys()) {
      if (!known.has(key)) {
        skip(`${owner} sets the transition's ${key}`);
      }
    }
    if (isSpring) {
      const bounceNode = fields.get('bounce');
      if (bounceNode === undefined) {
        skip(`${owner} is a spring without a bounce`);
      }
      const bounce = this.motionNumber(bounceNode, owner);
      return { code: `Transition::spring(${duration}, ${bounce})`, delay };
    }
    if (typeNode !== undefined) {
      skip(`${owner} has the transition type ${typeNode.getText(this.source)}`);
    }
    const isInstant = duration === '0.0' && !fields.has('ease');
    if (isInstant) {
      return { code: 'Transition::Instant', delay };
    }
    const easeNode = fields.get('ease');
    const namedCurve = this.namedCurve(easeNode);
    if (namedCurve !== null) {
      return { code: `Transition::tween(${duration}, ${namedCurve})`, delay };
    }
    const isCurve = easeNode !== undefined && ts.isArrayLiteralExpression(easeNode) && easeNode.elements.length === 4;
    if (!isCurve) {
      skip(`${owner} has an ease that is not a cubic bezier`);
    }
    const points = easeNode.elements.map((element) => this.motionNumber(element, owner));
    this.useCrate('motion::CubicBezier');
    const curve = `CubicBezier::new(${points.join(', ')})`;
    return { code: `Transition::tween(${duration}, ${curve})`, delay };
  }

  spreadTransition(node, owner) {
    const spreads = node.properties.filter((property) => ts.isSpreadAssignment(property));
    if (spreads.length === 0) {
      return null;
    }
    const [spread] = spreads;
    const spreadName = unwrap(spread.expression);
    const spreadsOne = spreads.length === 1 && ts.isIdentifier(spreadName);
    if (!spreadsOne) {
      skip(`${owner} spreads more than one transition constant`);
    }
    const base = this.scope.get(spreadName.text);
    const isTransition = base !== undefined && base.type === 'Transition';
    if (!isTransition) {
      skip(`${owner} spreads ${spreadName.text}, which is not a Transition constant`);
    }
    let opacityNode = null;
    for (const property of node.properties) {
      if (property === spread) {
        continue;
      }
      const isPlain = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      const isOpacity = isPlain && property.name.text === 'opacity';
      if (!isOpacity) {
        skip(`${owner} has a member that is not a plain property`);
      }
      opacityNode = unwrap(property.initializer);
    }
    const isOpacityObject = opacityNode !== null && ts.isObjectLiteralExpression(opacityNode);
    if (!isOpacityObject) {
      skip(`${owner} spreads a transition without a transition of its opacity`);
    }
    return { base, opacityNode };
  }

  collectSpreadTransition(name, rust, spread, order) {
    const opacity = this.motionTransition(spread.opacityNode, `${name}.opacity`);
    const hasOwnDelay = opacity.delay !== '0.0';
    if (hasOwnDelay) {
      skip(`${name}.opacity waits a delay of its own`);
    }
    this.useCrate('motion::Transition');
    const base = spread.base;
    this.useConstant(base);
    const opacityRust = `${rust}_OPACITY`;
    const binding = { kind: 'const', rust, type: 'Transition', delay: base.delay, opacity: opacityRust };
    this.scope.set(name, binding);
    this.items.push({ order, code: `const ${rust}: Transition = ${base.rust};` });
    this.items.push({ order, code: `const ${opacityRust}: Transition = ${opacity.code};` });
  }

  curveConstantOf(node, typeNode, name) {
    const isTuple = typeNode !== undefined && ts.isTupleTypeNode(typeNode);
    if (!isTuple) {
      return null;
    }
    const takesNumbers = typeNode.elements.every((element) => element.kind === K.NumberKeyword);
    const isCurveType = typeNode.elements.length === 4 && takesNumbers;
    const isList = ts.isArrayLiteralExpression(node);
    if (!isCurveType || !isList) {
      return null;
    }
    const points = node.elements.map((element) => this.motionNumber(element, name));
    return `CubicBezier::new(${points.join(', ')})`;
  }

  namedCurve(easeNode) {
    const isName = easeNode !== undefined && ts.isIdentifier(easeNode);
    if (!isName) {
      return null;
    }
    const binding = this.scope.get(easeNode.text);
    const isConstant = binding !== undefined && binding.kind === 'const';
    const isCurveConstant = isConstant && binding.type === 'CubicBezier';
    if (!isCurveConstant) {
      return null;
    }
    this.useConstant(binding);
    return binding.rust;
  }

  motionNumber(node, owner) {
    const inner = unwrap(node);
    const isNegative = ts.isPrefixUnaryExpression(inner) && inner.operator === K.MinusToken;
    let literal = inner;
    let sign = '';
    if (isNegative) {
      literal = unwrap(inner.operand);
      sign = '-';
    }
    if (!ts.isNumericLiteral(literal)) {
      skip(`${owner} has a motion value that is not a number`);
    }
    const text = literal.text;
    const isWhole = /^[0-9]+$/.test(text);
    if (isWhole) {
      return `${sign}${text}.0`;
    }
    return `${sign}${text}`;
  }

  motionSpec() {
    if (this.foundMotionSpec !== undefined) {
      return this.foundMotionSpec;
    }
    const specs = this.ownMotionSpecs();
    if (specs.length === 0) {
      skip('Variants without a motion element');
    }
    const [first] = specs;
    const firstText = JSON.stringify(first);
    for (const spec of specs) {
      const isSame = JSON.stringify(spec) === firstText;
      if (!isSame) {
        skip('motion elements play their looks differently');
      }
    }
    this.foundMotionSpec = first;
    return first;
  }

  ownMotionSpecs() {
    const specs = [];
    const visit = (node) => {
      const isElement = ts.isJsxOpeningElement(node) || ts.isJsxSelfClosingElement(node);
      if (isElement) {
        const spec = this.elementMotionSpec(node);
        if (spec !== null) {
          specs.push(spec);
        }
      }
      ts.forEachChild(node, visit);
    };
    visit(this.source);
    return specs;
  }

  lookSpecOf(node, owner) {
    const ownSpecs = this.ownMotionSpecs();
    const importers = this.input.importers ?? [];
    const playsOwnLooks = ownSpecs.length > 0;
    const hasImporters = importers.length > 0;
    const takesImporterLabels = !playsOwnLooks && hasImporters;
    if (!takesImporterLabels) {
      return this.motionSpec();
    }
    const labels = new Set();
    for (const property of node.properties) {
      const hasName = property.name !== undefined && ts.isIdentifier(property.name);
      if (hasName) {
        labels.add(property.name.text);
      }
    }
    const fitting = [];
    for (const spec of this.importerMotionSpecs()) {
      const namesInitial = labels.has(spec.initial);
      const namesAnimate = labels.has(spec.animate);
      const namesExit = labels.has(spec.exit);
      const namesLooks = namesInitial && namesAnimate && namesExit;
      if (namesLooks) {
        fitting.push(spec);
      }
    }
    if (fitting.length === 0) {
      skip(`no file that imports it plays ${owner}`);
    }
    const [first] = fitting;
    const firstText = JSON.stringify(first);
    for (const spec of fitting) {
      const isSame = JSON.stringify(spec) === firstText;
      if (!isSame) {
        skip('motion elements play their looks differently');
      }
    }
    return first;
  }

  importerMotionSpecs() {
    if (this.foundImporterSpecs !== undefined) {
      return this.foundImporterSpecs;
    }
    const specs = [];
    for (const importer of this.input.importers) {
      const specsOfFile = importerFileSpecs(importer);
      specs.push(...specsOfFile);
    }
    this.foundImporterSpecs = specs;
    return specs;
  }

  elementMotionSpec(opening) {
    const tag = opening.tagName;
    const isMember = ts.isPropertyAccessExpression(tag) && ts.isIdentifier(tag.expression);
    if (!isMember) {
      return null;
    }
    const binding = this.scope.get(tag.expression.text);
    const isMotion = binding !== undefined && binding.kind === 'motion';
    if (!isMotion) {
      return null;
    }
    const playsPresence = opening.attributes.properties.some(isPresenceAttribute);
    if (playsPresence) {
      return null;
    }
    const spec = { initial: null, animate: null, exit: null, transition: null };
    for (const attribute of opening.attributes.properties) {
      if (ts.isJsxSpreadAttribute(attribute)) {
        skip('spread attributes on a motion element');
      }
      const name = attribute.name.getText(this.source);
      const isLabel = name === 'initial' || name === 'animate' || name === 'exit';
      const initializer = attribute.initializer;
      if (isLabel) {
        const isText = initializer !== undefined && ts.isStringLiteral(initializer);
        if (!isText) {
          skip(`motion element whose ${name} is not a look's name`);
        }
        spec[name] = initializer.text;
        continue;
      }
      if (name === 'transition') {
        const expression = initializer?.expression;
        const isName = expression !== undefined && ts.isIdentifier(expression);
        if (!isName) {
          skip('motion element whose transition is not a constant');
        }
        spec.transition = expression.text;
      }
    }
    const hasLabels = spec.initial !== null && spec.animate !== null && spec.exit !== null;
    if (!hasLabels) {
      skip('motion element without initial, animate and exit');
    }
    return spec;
  }

  presenceMotionOf(node, owner) {
    const spec = this.lookSpecOf(node, owner);
    const looks = new Map();
    for (const property of node.properties) {
      const isLook = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      if (!isLook) {
        skip(`${owner} has a look that is not a plain property`);
      }
      const look = unwrap(property.initializer);
      if (!ts.isObjectLiteralExpression(look)) {
        skip(`${owner} has a look that is not an object`);
      }
      looks.set(property.name.text, this.motionLook(look, `${owner}.${property.name.text}`));
    }
    const lookOf = (label) => {
      const look = looks.get(label);
      if (look === undefined) {
        skip(`${owner} has no look ${label}`);
      }
      return look;
    };
    const initial = lookOf(spec.initial);
    const animate = lookOf(spec.animate);
    const exit = lookOf(spec.exit);
    let elementTransition = null;
    if (spec.transition !== null) {
      elementTransition = this.scope.get(spec.transition);
      const isTransition = elementTransition !== undefined && elementTransition.type === 'Transition';
      if (!isTransition) {
        skip(`the transition ${spec.transition} is not a Transition constant`);
      }
      this.useConstant(elementTransition);
    }
    const enter = animate.transition ?? elementTransition;
    const leave = exit.transition ?? elementTransition;
    const hasTransitions = enter !== null && leave !== null;
    if (!hasTransitions) {
      skip(`${owner} plays motion's default transition`);
    }
    this.useCrate('motion::PresenceMotion');
    const fields = [
      `initial: ${lookCode(initial, null)}`,
      `animate: ${lookCode(animate, enter)}`,
      `exit: ${lookCode(exit, leave)}`,
      `transition: ${enter.rust}`,
      `delay: ${enter.delay}`,
      `exit_transition: ${leave.rust}`,
      `exit_delay: ${leave.delay}`,
    ];
    return `PresenceMotion { ${fields.join(', ')} }`;
  }

  collectPresenceProps(name, rust, node, order, isExported) {
    if (!ts.isObjectLiteralExpression(node)) {
      skip(`presence ${name} that is not an object`);
    }
    const code = this.presenceCode(node, name);
    const binding = { kind: 'const', rust, type: 'PresenceMotion' };
    this.scope.set(name, binding);
    const visibility = visibilityOf(isExported);
    this.items.push({ order, code: `${visibility}const ${rust}: PresenceMotion = ${code};` });
    this.exportConstant(name, binding, isExported);
  }

  presenceCode(node, name) {
    const fields = new Map();
    for (const property of node.properties) {
      const isPlain = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      if (!isPlain) {
        skip(`${name} has a member that is not a plain property`);
      }
      fields.set(property.name.text, unwrap(property.initializer));
    }
    const lookOf = (key) => {
      const look = fields.get(key);
      const isObject = look !== undefined && ts.isObjectLiteralExpression(look);
      if (!isObject) {
        skip(`${name}.${key} is not an object`);
      }
      return this.motionLook(look, `${name}.${key}`);
    };
    const initial = lookOf('initial');
    const animate = lookOf('animate');
    const exit = lookOf('exit');
    let elementTransition = null;
    const transitionNode = fields.get('transition');
    if (transitionNode !== undefined) {
      const isName = ts.isIdentifier(transitionNode);
      if (isName) {
        elementTransition = this.scope.get(transitionNode.text);
      }
      const isTransition = elementTransition !== undefined && elementTransition !== null && elementTransition.type === 'Transition';
      if (!isTransition) {
        skip(`${name}.transition is not a Transition constant`);
      }
      this.useConstant(elementTransition);
    }
    const known = new Set(['initial', 'animate', 'exit', 'transition']);
    for (const key of fields.keys()) {
      if (!known.has(key)) {
        skip(`${name} with ${key}`);
      }
    }
    const enter = animate.transition ?? elementTransition;
    const leave = exit.transition ?? elementTransition;
    const hasTransitions = enter !== null && leave !== null;
    if (!hasTransitions) {
      skip(`${name} plays motion's default transition`);
    }
    this.useCrate('motion::PresenceMotion');
    const parts = [
      `initial: ${lookCode(initial, null)}`,
      `animate: ${lookCode(animate, enter)}`,
      `exit: ${lookCode(exit, leave)}`,
      `transition: ${enter.rust}`,
      `delay: ${enter.delay}`,
      `exit_transition: ${leave.rust}`,
      `exit_delay: ${leave.delay}`,
    ];
    return `PresenceMotion { ${parts.join(', ')} }`;
  }

  motionLook(node, owner) {
    const fields = [];
    let transition = null;
    for (const property of node.properties) {
      const isPlain = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      if (!isPlain) {
        skip(`${owner} has a member that is not a plain property`);
      }
      const key = property.name.text;
      const initializer = unwrap(property.initializer);
      if (key === 'transition') {
        if (!ts.isIdentifier(initializer)) {
          skip(`${owner} carries a transition that is not a constant`);
        }
        const binding = this.scope.get(initializer.text);
        const isTransition = binding !== undefined && binding.type === 'Transition';
        if (!isTransition) {
          skip(`${owner} carries a transition that is not a Transition constant`);
        }
        this.useConstant(binding);
        transition = binding;
        continue;
      }
      fields.push(this.targetField(key, initializer, owner));
    }
    this.useCrate('motion::Target');
    const setsOpacity = fields.some((field) => field.startsWith('opacity:'));
    return { fields, transition, setsOpacity };
  }

  targetField(key, node, owner) {
    const numbers = new Set(['opacity', 'x', 'y', 'scale']);
    if (numbers.has(key)) {
      return `${key}: Some(${this.motionNumber(node, owner)})`;
    }
    if (key === 'filter') {
      if (!ts.isStringLiteral(node)) {
        skip(`${owner} has a filter that is not a text`);
      }
      const blur = /^blur\(([0-9.]+)px\)$/.exec(node.text);
      if (blur === null) {
        skip(`${owner} has a filter other than a blur`);
      }
      const radius = blur[1];
      const isWhole = /^[0-9]+$/.test(radius);
      let code = radius;
      if (isWhole) {
        code = `${radius}.0`;
      }
      return `blur: Some(${code})`;
    }
    if (key === 'height') {
      this.useCrate('motion::Length');
      const isAuto = ts.isStringLiteral(node) && node.text === 'auto';
      if (isAuto) {
        return 'height: Some(Length::Auto)';
      }
      return `height: Some(Length::Px(${this.motionNumber(node, owner)}))`;
    }
    const paddings = new Map([
      ['paddingTop', 'padding_top'],
      ['paddingBottom', 'padding_bottom'],
    ]);
    const padding = paddings.get(key);
    if (padding !== undefined) {
      return `${padding}: Some(${this.motionNumber(node, owner)})`;
    }
    skip(`${owner} sets ${key}`);
  }

  viewRecordOf(declaration, node, order) {
    const typeNode = declaration.type;
    const isRecord = typeNode !== undefined && ts.isTypeReferenceNode(typeNode) && typeNode.typeName.getText(this.source) === 'Record';
    if (!isRecord) {
      return null;
    }
    const [keyNode, valueNode] = typeNode.typeArguments ?? [];
    const drawsViews = valueNode !== undefined && ts.isFunctionTypeNode(valueNode) && valueNode.parameters.length === 0;
    if (!drawsViews) {
      return null;
    }
    const enumType = this.declaredEnum(keyNode);
    if (enumType === null) {
      skip(`${declaration.name.text} has the type ${typeNode.getText(this.source)}`);
    }
    if (!ts.isObjectLiteralExpression(node)) {
      skip(`${declaration.name.text} is no object literal`);
    }
    const entries = new Map();
    for (const [key, entryNode] of this.objectEntries(node, declaration.name.text)) {
      const entryInner = unwrap(entryNode);
      if (!ts.isIdentifier(entryInner)) {
        skip(`${declaration.name.text}.${key} is no component`);
      }
      entries.set(key, entryInner.text);
    }
    const base = snake(singularPascal(declaration.name.text));
    return { kind: 'view-record', name: declaration.name.text, base, enumType, entries, order, rust: null };
  }

  structRecordOf(declaration, node, order) {
    const typeNode = declaration.type;
    const shape = recordShapeOf(typeNode, this.source);
    if (shape === null) {
      return null;
    }
    const { keyNode, valueNode, isPartial } = shape;
    const holdsObjects = valueNode !== undefined && ts.isTypeLiteralNode(valueNode);
    const namedStruct = this.namedObjectType(valueNode);
    const holdsNamedObjects = namedStruct !== null;
    const holdsTexts = valueNode !== undefined && valueNode.kind === K.StringKeyword;
    const holdsIcons = this.isIconTypeNode(valueNode);
    const valueType = this.recordValueType(valueNode, node, declaration.name.text);
    const holdsValues = valueType !== null;
    const isStructRecord = holdsObjects || holdsNamedObjects || holdsTexts || holdsIcons || holdsValues;
    if (!isStructRecord) {
      return null;
    }
    const name = declaration.name.text;
    const isTextKeyed = keyNode !== undefined && keyNode.kind === K.StringKeyword;
    const enumType = this.declaredEnum(keyNode);
    const hasKey = isTextKeyed || enumType !== null;
    if (!hasKey) {
      skip(`${name} has the type ${typeNode.getText(this.source)}`);
    }
    if (!ts.isObjectLiteralExpression(node)) {
      skip(`${name} is no object literal`);
    }
    const base = snake(singularPascal(name));
    const isOptional = isTextKeyed || isPartial;
    const holds = { holdsTexts, holdsIcons, valueType, holdsNamedObjects, namedStruct };
    const record = this.structRecordValues(name, base, enumType, node, order, holds);
    record.isOptional = isOptional;
    return record;
  }

  structRecordValues(name, base, enumType, node, order, holds) {
    const { holdsTexts, holdsIcons, valueType, holdsNamedObjects, namedStruct } = holds;
    if (holdsTexts) {
      return this.textsRecordOf(name, base, enumType, node, order);
    }
    if (holdsIcons) {
      return this.iconsRecordOf(name, base, enumType, node, order);
    }
    const holdsValues = valueType !== null;
    if (holdsValues) {
      return this.valuesRecordOf(name, base, enumType, valueType, node, order);
    }
    let structName = singularPascal(name);
    if (holdsNamedObjects) {
      structName = namedStruct;
    }
    const values = new Map();
    for (const [key, entryNode] of this.objectEntries(node, name)) {
      const entry = unwrap(entryNode);
      if (!ts.isObjectLiteralExpression(entry)) {
        skip(`${name}.${key} is no object`);
      }
      const owner = `${name}.${key}`;
      if (holdsNamedObjects) {
        values.set(key, this.structValue(structName, entry, owner));
        continue;
      }
      const field = this.nestedObject(structName, entry, owner, false, order);
      values.set(key, field.code);
    }
    return { kind: 'struct-record', name, base, enumType, structName, values, order, rust: null };
  }

  textsRecordOf(name, base, enumType, node, order) {
    const values = new Map();
    for (const [key, entryNode] of this.objectEntries(node, name)) {
      const entry = unwrap(entryNode);
      const isText = ts.isStringLiteral(entry) || ts.isNoSubstitutionTemplateLiteral(entry);
      if (isText) {
        values.set(key, rustString(entry.text));
        continue;
      }
      const folded = this.foldedTemplate(entry);
      if (folded === null) {
        skip(`${name}.${key} is no text`);
      }
      values.set(key, rustString(folded));
    }
    return { kind: 'struct-record', name, base, enumType, structName: null, values, order, rust: null };
  }

  recordValueType(valueNode, node, owner) {
    if (valueNode === undefined) {
      return null;
    }
    if (valueNode.kind === K.NumberKeyword) {
      return this.recordNumberType([node]);
    }
    if (valueNode.kind === K.BooleanKeyword) {
      return 'bool';
    }
    const isList = ts.isArrayTypeNode(valueNode);
    if (isList) {
      return this.declaredFieldType(valueNode, owner);
    }
    const enumType = this.declaredEnum(valueNode);
    if (enumType !== null) {
      return `enum:${enumType.name}`;
    }
    return null;
  }

  recordNumberType(objects) {
    for (const node of objects) {
      if (!ts.isObjectLiteralExpression(node)) {
        continue;
      }
      for (const property of node.properties) {
        const isAssignment = ts.isPropertyAssignment(property);
        if (!isAssignment) {
          continue;
        }
        const number = this.numberLiteral(unwrap(property.initializer));
        const hasFraction = number !== null && number.type === 'f64';
        if (hasFraction) {
          return 'f64';
        }
      }
    }
    return 'i32';
  }

  valuesRecordOf(name, base, enumType, valueType, node, order) {
    const values = new Map();
    for (const [key, entryNode] of this.objectEntries(node, name)) {
      const code = this.fieldCode(valueType, entryNode, `${name}.${key}`);
      values.set(key, code);
    }
    return { kind: 'struct-record', name, base, enumType, structName: null, valueType, values, order, rust: null };
  }

  isIconTypeNode(typeNode) {
    const isNamed = typeNode !== undefined && ts.isTypeReferenceNode(typeNode) && ts.isIdentifier(typeNode.typeName);
    if (!isNamed) {
      return false;
    }
    return this.importsIconType(typeNode.typeName.text);
  }

  iconsRecordOf(name, base, enumType, node, order) {
    const values = new Map();
    for (const [key, entryNode] of this.objectEntries(node, name)) {
      const entry = unwrap(entryNode);
      if (!ts.isIdentifier(entry)) {
        skip(`${name}.${key} is no icon`);
      }
      const binding = this.scope.get(entry.text);
      const isIcon = binding !== undefined && binding.kind === 'icon';
      if (!isIcon) {
        skip(`${name}.${key} is no icon`);
      }
      values.set(key, binding.rust);
    }
    return { kind: 'struct-record', name, base, enumType, structName: null, valueType: 'Icon', values, order, rust: null };
  }

  namedObjectType(typeNode) {
    if (typeNode === undefined) {
      return null;
    }
    const isNamed = ts.isTypeReferenceNode(typeNode) && ts.isIdentifier(typeNode.typeName);
    if (!isNamed) {
      return null;
    }
    const binding = this.scope.get(typeNode.typeName.text);
    const isObjectType = binding !== undefined && binding.kind === 'object-type';
    if (isObjectType) {
      return this.structOfType(binding);
    }
    const isStructType = binding !== undefined && binding.kind === 'struct-type';
    if (isStructType) {
      return binding.struct;
    }
    return null;
  }

  structRecordFunction(record) {
    if (record.rust !== null) {
      return record.rust;
    }
    const rust = this.helperName(`${record.base}_of`);
    const { parameter, parameterType, arms } = this.structRecordArms(record);
    const visibility = visibilityOf(record.isExported === true);
    const returnType = recordReturnTypeOf(record);
    const holdsIcons = record.valueType === 'Icon';
    if (holdsIcons) {
      this.needsIconTypes = true;
      for (const icon of record.values.values()) {
        this.useIcon(icon);
      }
    }
    const lines = [
      `${visibility}fn ${rust}(${parameter}: ${parameterType}) -> ${returnType} {`,
      `    match ${parameter} {`,
      ...arms,
      '    }',
      '}',
    ];
    this.items.push({ order: record.order, code: lines.join('\n') });
    record.rust = rust;
    return rust;
  }

  structRecordArms(record) {
    const isOptional = record.isOptional === true;
    const isTextKeyed = record.enumType === null;
    if (isTextKeyed) {
      const arms = [];
      for (const [text, code] of record.values) {
        const valueCode = recordValueOf(record, code);
        arms.push(`        ${rustString(text)} => Some(${valueCode}),`);
      }
      arms.push('        _ => None,');
      return { parameter: 'key', parameterType: '&str', arms };
    }
    const { name: enumName, variants } = record.enumType;
    const arms = [];
    let lacksSome = false;
    for (const [text, variant] of Object.entries(variants)) {
      const code = record.values.get(text);
      const isMissing = code === undefined;
      if (isMissing && isOptional) {
        lacksSome = true;
        continue;
      }
      if (isMissing) {
        skip(`${record.name} lacks ${text}`);
      }
      let valueCode = recordValueOf(record, code);
      if (isOptional) {
        valueCode = `Some(${valueCode})`;
      }
      arms.push(`        ${enumName}::${variant} => ${valueCode},`);
    }
    if (lacksSome) {
      arms.push('        _ => None,');
    }
    return { parameter: snake(enumName), parameterType: enumName, arms };
  }

  viewRecordFunction(record) {
    if (record.rust !== null) {
      return record.rust;
    }
    const { name: enumName, variants } = record.enumType;
    const rust = this.helperName(`${record.base}_of`);
    const parameter = record.base;
    const arms = [];
    for (const [text, variant] of Object.entries(variants)) {
      const component = record.entries.get(text);
      if (component === undefined) {
        skip(`${record.name} lacks ${text}`);
      }
      const binding = this.scope.get(component);
      const isLocalComponent = binding !== undefined && binding.kind === 'component' && binding.isLocal === true;
      if (!isLocalComponent) {
        skip(`${record.name}.${text} is no component of the file`);
      }
      const hasRequired = Object.values(binding.props).some((prop) => prop.required === true);
      if (hasRequired) {
        skip(`${record.name}.${text} takes props`);
      }
      if (this.isLeptos) {
        arms.push(`        ${enumName}::${variant} => view! { <${binding.rust} /> }.into_any(),`);
      } else {
        arms.push(`        ${enumName}::${variant} => rsx! { ${binding.rust} {} },`);
      }
    }
    const returnType = this.texts.recordViewType;
    const lines = [
      `fn ${rust}(${parameter}: ${enumName}) -> ${returnType} {`,
      `    match ${parameter} {`,
      ...arms,
      '    }',
      '}',
    ];
    this.items.push({ order: record.order, code: lines.join('\n') });
    record.rust = rust;
    return rust;
  }

  viewPick(initializer, context) {
    const inner = unwrap(initializer);
    if (!ts.isElementAccessExpression(inner)) {
      return null;
    }
    const object = unwrap(inner.expression);
    if (!ts.isIdentifier(object)) {
      return null;
    }
    const record = context.scope.get(object.text);
    const isRecord = record !== undefined && record.kind === 'view-record';
    if (!isRecord) {
      return null;
    }
    const key = this.expression(inner.argumentExpression, context);
    const keyType = `enum:${record.enumType.name}`;
    if (key.type !== keyType) {
      skip(`${record.name} read with a ${key.type}`);
    }
    if (key.reads.length > 0) {
      skip(`${record.name} read with a value that follows state`);
    }
    const rust = this.viewRecordFunction(record);
    return { kind: 'view-pick', code: `${rust}(${key.code})` };
  }

  declaredStruct(typeNode, owner) {
    if (typeNode === undefined) {
      return null;
    }
    if (ts.isTypeLiteralNode(typeNode)) {
      return this.inlineStruct(typeNode, owner);
    }
    const isNamed = ts.isTypeReferenceNode(typeNode) && ts.isIdentifier(typeNode.typeName);
    if (isNamed) {
      const binding = this.scope.get(typeNode.typeName.text);
      const isObjectType = binding !== undefined && binding.kind === 'object-type';
      if (isObjectType) {
        return this.structOfType(binding);
      }
      const isObjectUnion = binding !== undefined && binding.kind === 'object-union';
      if (isObjectUnion) {
        return this.unionOfType(binding);
      }
    }
    skip(`${owner} has the type ${typeNode.getText(this.source)}`);
  }

  inlineStruct(literal, owner) {
    let statement = literal.parent;
    while (statement !== undefined && !ts.isVariableStatement(statement)) {
      statement = statement.parent;
    }
    if (statement === undefined) {
      skip(`${owner} has the type ${literal.getText(this.source)}`);
    }
    let rust = singularPascal(owner);
    const isTaken = this.scope.get(rust) !== undefined || this.structs.has(rust);
    if (isTaken) {
      rust = `${rust}Item`;
    }
    const binding = { kind: 'object-type', statement, literal, rust, struct: null };
    return this.structOfType(binding);
  }

  declaredRowStruct(typeNode, owner) {
    if (typeNode === undefined) {
      return null;
    }
    if (ts.isArrayTypeNode(typeNode)) {
      return this.declaredStruct(typeNode.elementType, owner);
    }
    skip(`${owner} has the type ${typeNode.getText(this.source)}`);
  }

  collectObject(name, rust, node, order, typeNode, isExported) {
    let structName = this.declaredStruct(typeNode, name);
    let code = '';
    if (structName === null) {
      structName = pascal(name);
      const entryStruct = this.declaredEntryStruct(node);
      code = this.objectStruct(structName, node, name, isExported, order, entryStruct);
    } else {
      code = this.structValue(structName, node, name);
    }
    const binding = { kind: 'const', rust, type: `struct:${structName}`, struct: structName };
    this.scope.set(name, binding);
    const visibility = visibilityOf(isExported);
    this.items.push({ order, code: `${visibility}const ${rust}: ${structName} = ${code};` });
    this.exportConstant(name, binding, isExported);
  }

  objectEntries(node, owner) {
    const entries = [];
    for (const property of node.properties) {
      const isPlain = ts.isPropertyAssignment(property) || ts.isShorthandPropertyAssignment(property);
      if (!isPlain) {
        skip(`object in ${owner} with ${kindName(property)}`);
      }
      const key = property.name.text;
      if (key === undefined) {
        skip(`object in ${owner} with a computed key`);
      }
      let valueNode = property.initializer;
      if (ts.isShorthandPropertyAssignment(property)) {
        valueNode = property.name;
      }
      entries.push([key, valueNode]);
    }
    return entries;
  }

  objectStruct(structName, node, owner, isPublic, order, entryStruct = null) {
    const entries = this.objectEntries(node, owner);
    let sharedName = entryStruct;
    if (sharedName === null) {
      sharedName = this.sharedShapeName(entries, owner);
    }
    const fieldTypes = new Map();
    const values = [];
    for (const [key, valueNode] of entries) {
      const fieldOwner = `${owner}.${key}`;
      const inner = unwrap(valueNode);
      let field = null;
      if (ts.isObjectLiteralExpression(inner)) {
        let nestedName = `${structName}${pascal(key)}`;
        if (sharedName !== null) {
          nestedName = sharedName;
        }
        field = this.nestedObject(nestedName, inner, fieldOwner, isPublic, order);
      } else if (this.isPlainObjectList(valueNode)) {
        const nestedName = `${structName}${singularPascal(key)}`;
        field = this.nestedList(nestedName, inner, fieldOwner, isPublic, order);
      } else {
        field = this.fieldValue(valueNode, fieldOwner);
      }
      const rust = localName(key);
      fieldTypes.set(key, { rust, type: field.type });
      values.push(`${rust}: ${field.code}`);
    }
    this.defineStruct(structName, fieldTypes, isPublic, order);
    return `${structName} { ${values.join(', ')} }`;
  }

  isPlainObjectList(node) {
    const isList = isObjectList(unwrap(node));
    const declaresRows = this.declaredRows(node) !== null;
    return isList && !declaresRows;
  }

  nestedList(structName, node, owner, isPublic, order) {
    const codes = [];
    node.elements.forEach((element, index) => {
      const elementOwner = `${owner}[${index}]`;
      const value = this.nestedObject(structName, unwrap(element), elementOwner, isPublic, order);
      codes.push(value.code);
    });
    const code = `&[${codes.join(', ')}]`;
    return { code, type: `array:struct:${structName}` };
  }

  sharedShapeName(entries, owner) {
    const hasSeveral = entries.length > 1;
    if (!hasSeveral) {
      return null;
    }
    let keys = null;
    for (const [, valueNode] of entries) {
      const inner = unwrap(valueNode);
      if (!ts.isObjectLiteralExpression(inner)) {
        return null;
      }
      const innerEntries = this.objectEntries(inner, owner);
      const innerKeys = innerEntries.map(([key]) => key);
      const entryKeys = innerKeys.join(',');
      if (keys === null) {
        keys = entryKeys;
        continue;
      }
      if (entryKeys !== keys) {
        return null;
      }
    }
    return singularPascal(owner);
  }

  nestedObject(structName, node, owner, isPublic, order) {
    const type = `struct:${structName}`;
    const isKnown = this.structs.has(structName);
    if (isKnown) {
      const code = this.structValue(structName, node, owner);
      return { code, type };
    }
    const code = this.objectStruct(structName, node, owner, isPublic, order);
    return { code, type };
  }

  structValue(structName, node, owner, tagKey = null) {
    const union = this.unions.get(structName);
    if (union !== undefined) {
      return this.unionValue(union, node, owner);
    }
    const fieldTypes = this.structs.get(structName);
    const given = new Map();
    for (const [key, valueNode] of this.objectEntries(node, owner)) {
      if (key === tagKey) {
        continue;
      }
      if (!fieldTypes.has(key)) {
        skip(`${owner} has ${key}, which ${structName} lacks`);
      }
      given.set(key, valueNode);
    }
    const values = [];
    for (const [key, field] of fieldTypes) {
      const valueNode = given.get(key);
      const code = this.fieldCode(field.type, valueNode, `${owner}.${key}`);
      values.push(this.fieldInit(structName, key, `${field.rust}: ${code}`));
    }
    return `${structName} { ${values.join(', ')} }`;
  }

  fieldCode(type, valueNode, owner) {
    const isOptional = type.startsWith('option:');
    if (valueNode === undefined) {
      if (!isOptional) {
        skip(`${owner} is missing`);
      }
      return 'None';
    }
    let inner = type;
    if (isOptional) {
      inner = type.slice('option:'.length);
    }
    const valueInner = unwrap(valueNode);
    const isNone = isOptional && isNullLiteral(valueInner);
    if (isNone) {
      return 'None';
    }
    const isStruct = inner.startsWith('struct:');
    const isObject = ts.isObjectLiteralExpression(valueInner);
    const isEnum = inner.startsWith('enum:');
    const isList = inner.startsWith('array:') && inner !== 'array:str';
    const isListLiteral = ts.isArrayLiteralExpression(valueInner);
    let code = '';
    if (isStruct && isObject) {
      code = this.structValue(inner.slice('struct:'.length), valueInner, owner);
    } else if (isEnum) {
      code = this.enumValue(inner, valueInner, owner);
    } else if (isList && isListLiteral) {
      code = this.listFieldCode(inner.slice('array:'.length), valueInner, owner);
    } else {
      const field = this.fieldValue(valueNode, owner);
      const isSame = field.type === inner;
      const isWidened = field.type === 'i32' && inner === 'f64';
      const isUnsigned = UNSIGNED_TYPES.has(inner);
      const isCountLiteral = isUnsigned && isWholeLiteral(field);
      const fits = isSame || isWidened || isCountLiteral;
      if (!fits) {
        skip(`${owner} holds a ${field.type} where its type says ${inner}`);
      }
      code = this.coerceConstant(field, inner);
    }
    if (isOptional) {
      return `Some(${code})`;
    }
    return code;
  }

  listFieldCode(element, node, owner) {
    const codes = [];
    node.elements.forEach((elementNode, index) => {
      const code = this.fieldCode(element, elementNode, `${owner}[${index}]`);
      codes.push(code);
    });
    return `&[${codes.join(', ')}]`;
  }

  splitTextOf(node) {
    const isCall = ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression);
    const isSplit = isCall && node.expression.name.text === 'split' && node.arguments.length === 1;
    if (!isSplit) {
      return null;
    }
    const separator = this.knownText(unwrap(node.arguments[0]));
    const text = this.moduleText(unwrap(node.expression.expression));
    const isKnown = separator !== null && text !== null;
    if (!isKnown) {
      return null;
    }
    return text.split(separator);
  }

  moduleText(node) {
    const known = this.knownText(node);
    if (known !== null) {
      return known;
    }
    const isField = ts.isPropertyAccessExpression(node) && ts.isIdentifier(node.expression);
    if (!isField) {
      return null;
    }
    const object = moduleObjectOf(this.source, node.expression.text);
    if (object === null) {
      return null;
    }
    for (const property of object.properties) {
      const isNamed = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      const isWanted = isNamed && property.name.text === node.name.text;
      if (!isWanted) {
        continue;
      }
      const initial = unwrap(property.initializer);
      const isText = ts.isStringLiteral(initial) || ts.isNoSubstitutionTemplateLiteral(initial);
      if (!isText) {
        return null;
      }
      return initial.text;
    }
    return null;
  }

  collectTexts(name, rust, words, order, isExported) {
    const texts = words.map(rustString);
    const count = words.length;
    if (isExported) {
      const binding = { kind: 'const', rust, type: 'array:str', length: count, isSlice: true };
      this.scope.set(name, binding);
      this.items.push({ order, code: `pub const ${rust}: &[&str] = &[${texts.join(', ')}];` });
      this.exportConstant(name, binding, isExported);
      return;
    }
    this.scope.set(name, { kind: 'const', rust, type: 'array:str', length: count });
    this.items.push({ order, code: `const ${rust}: [&str; ${count}] = [${texts.join(', ')}];` });
  }

  collectCounts(name, rust, values, order, isExported) {
    const count = values.length;
    const counts = values.map(String);
    if (isExported) {
      const binding = { kind: 'const', rust, type: 'array:usize', length: count, values, isSlice: true };
      this.scope.set(name, binding);
      this.items.push({ order, code: `pub const ${rust}: &[usize] = &[${counts.join(', ')}];` });
      this.exportConstant(name, binding, isExported);
      return;
    }
    this.scope.set(name, { kind: 'const', rust, type: 'array:usize', length: count, values });
    this.items.push({ order, code: `const ${rust}: [usize; ${count}] = [${counts.join(', ')}];` });
  }

  indexValuesOf(node) {
    const indexCount = this.indexCountOf(node);
    if (indexCount !== null) {
      return Array.from({ length: indexCount }, (_, index) => index);
    }
    const isTwoArgumentFrom = isArrayFromCall(node) && node.arguments.length === 2;
    if (!isTwoArgumentFrom) {
      return null;
    }
    const [shape, mapper] = node.arguments.map(unwrap);
    const count = this.lengthOfShape(shape);
    const isArrow = ts.isArrowFunction(mapper) && mapper.parameters.length === 2;
    const isNamed = isArrow && ts.isIdentifier(mapper.parameters[1].name);
    if (count === null || !isNamed) {
      return null;
    }
    const parameter = mapper.parameters[1].name.text;
    const values = [];
    for (let index = 0; index < count; index++) {
      const number = this.countTerm(unwrap(mapper.body), parameter, index);
      const isCount = Number.isInteger(number) && number >= 0;
      if (!isCount) {
        return null;
      }
      values.push(number);
    }
    return values;
  }

  indexCountOf(node) {
    const isCall = ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression);
    if (!isCall) {
      return null;
    }
    const callee = node.expression;
    const isArray = ts.isIdentifier(callee.expression) && callee.expression.text === 'Array';
    const isArrayFrom = isArray && callee.name.text === 'from';
    const hasTwoArguments = node.arguments.length === 2;
    const isTwoArgumentFrom = isArrayFrom && hasTwoArguments;
    if (!isTwoArgumentFrom) {
      return null;
    }
    const [shape, mapper] = node.arguments.map(unwrap);
    const count = this.lengthOfShape(shape);
    if (count === null) {
      return null;
    }
    const isIndexMapper = isIndexArrow(mapper);
    if (!isIndexMapper) {
      return null;
    }
    return count;
  }

  lengthOfShape(shape) {
    const isObject = ts.isObjectLiteralExpression(shape);
    const hasOneEntry = isObject && shape.properties.length === 1;
    if (!hasOneEntry) {
      return null;
    }
    const [entry] = shape.properties;
    const isEntry = ts.isPropertyAssignment(entry) && ts.isIdentifier(entry.name);
    const isLength = isEntry && entry.name.text === 'length';
    if (!isLength) {
      return null;
    }
    const lengthNode = unwrap(entry.initializer);
    if (isCountLiteral(lengthNode)) {
      return Number(lengthNode.text);
    }
    if (ts.isBinaryExpression(lengthNode)) {
      return this.workedOutCount(lengthNode);
    }
    if (!ts.isIdentifier(lengthNode)) {
      return null;
    }
    const binding = this.scope.get(lengthNode.text);
    const isConstant = binding !== undefined && binding.kind === 'const';
    const isWholeConstant = isConstant && binding.type === 'i32' && Number.isInteger(binding.number);
    const isCount = isWholeConstant && binding.number >= 0;
    if (!isCount) {
      return null;
    }
    return binding.number;
  }

  workedOutCount(node) {
    const worked = this.constantArithmetic(node, 'i32');
    if (worked === null) {
      return null;
    }
    const isWhole = Number.isInteger(worked.number);
    const isCount = isWhole && worked.number >= 0;
    if (!isCount) {
      return null;
    }
    return worked.number;
  }

  mappedCountsOf(node) {
    const isCall = ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression);
    if (!isCall) {
      return null;
    }
    const callee = node.expression;
    const isMap = callee.name.text === 'map' && node.arguments.length === 1;
    const isNamedList = isMap && ts.isIdentifier(callee.expression);
    if (!isNamedList) {
      return null;
    }
    const list = this.scope.get(callee.expression.text);
    const isCountList = list !== undefined && list.kind === 'const' && list.type === 'array:usize';
    const hasValues = isCountList && list.values !== undefined;
    if (!hasValues) {
      return null;
    }
    const mapper = unwrap(node.arguments[0]);
    const isArrow = ts.isArrowFunction(mapper) && mapper.parameters.length === 1;
    const isNamedParameter = isArrow && ts.isIdentifier(mapper.parameters[0].name);
    if (!isNamedParameter) {
      return null;
    }
    const parameter = mapper.parameters[0].name.text;
    const counts = [];
    for (const entry of list.values) {
      const number = this.countTerm(unwrap(mapper.body), parameter, entry);
      const isWhole = Number.isInteger(number);
      const isCount = isWhole && number >= 0;
      if (!isCount) {
        return null;
      }
      counts.push(number);
    }
    return counts;
  }

  dropWrittenOutConstants(mapping) {
    const names = new Set();
    const visit = (node) => {
      if (ts.isIdentifier(node)) {
        names.add(node.text);
      }
      ts.forEachChild(node, visit);
    };
    visit(mapping.arguments[0]);
    for (const name of names) {
      const binding = this.scope.get(name);
      const isNumberConstant = binding !== undefined && binding.kind === 'const' && binding.type === 'i32';
      if (!isNumberConstant) {
        continue;
      }
      const uses = refUses(this.source, name);
      const areWrittenOut = uses.every((use) => this.isInWrittenOutCounts(use));
      if (!areWrittenOut) {
        continue;
      }
      const prefix = `const ${binding.rust}:`;
      const isOther = (item) => item.code === undefined || !item.code.startsWith(prefix);
      this.items = this.items.filter(isOther);
    }
  }

  dropFoldedTexts(style) {
    const names = new Set();
    const visit = (node) => {
      if (ts.isIdentifier(node)) {
        names.add(node.text);
      }
      ts.forEachChild(node, visit);
    };
    visit(style);
    for (const name of names) {
      const binding = this.scope.get(name);
      const isTextConstant = binding !== undefined && binding.kind === 'const' && binding.type === 'str';
      if (!isTextConstant) {
        continue;
      }
      const uses = refUses(this.source, name);
      const areWrittenOut = uses.every((use) => this.isInWrittenOutStyle(use));
      if (!areWrittenOut) {
        continue;
      }
      const prefix = `const ${binding.rust}:`;
      const isOther = (item) => item.code === undefined || !item.code.startsWith(prefix);
      this.items = this.items.filter(isOther);
    }
  }

  isInWrittenOutStyle(use) {
    let current = use.parent;
    while (current !== undefined) {
      const isDeclaration = ts.isVariableDeclaration(current) && ts.isIdentifier(current.name);
      if (isDeclaration) {
        const binding = this.scope.get(current.name.text);
        const isStyle = isStyleType(declaredOrCastType(current));
        const isWrittenOut = binding !== undefined && binding.kind === 'const' && binding.literal !== undefined;
        return isStyle && isWrittenOut;
      }
      current = current.parent;
    }
    return false;
  }

  isInWrittenOutCounts(use) {
    let current = use.parent;
    while (current !== undefined) {
      const isDeclaration = ts.isVariableDeclaration(current) && ts.isIdentifier(current.name);
      if (isDeclaration) {
        const binding = this.scope.get(current.name.text);
        const isCounts = binding !== undefined && binding.type === 'array:usize';
        return isCounts && binding.values !== undefined;
      }
      current = current.parent;
    }
    return false;
  }

  countTerm(node, parameter, entry) {
    const known = new Map([[parameter, entry]]);
    return this.knownTerm(node, known);
  }

  knownTerm(node, known) {
    const isKnown = ts.isIdentifier(node) && known.has(node.text);
    if (isKnown) {
      return known.get(node.text);
    }
    if (ts.isParenthesizedExpression(node)) {
      return this.knownTerm(node.expression, known);
    }
    if (!ts.isBinaryExpression(node)) {
      const term = this.constantTerm(node, 'i32');
      if (term === null) {
        return undefined;
      }
      return term.number;
    }
    const operator = ARITHMETIC_OPERATORS[node.operatorToken.kind];
    if (operator === undefined) {
      return undefined;
    }
    const left = this.knownTerm(unwrap(node.left), known);
    const right = this.knownTerm(unwrap(node.right), known);
    return workedOutNumber(left, operator, right);
  }

  builtRowsOf(node) {
    const isTwoArgumentFrom = isArrayFromCall(node) && node.arguments.length === 2;
    if (!isTwoArgumentFrom) {
      return null;
    }
    const [shape, mapper] = node.arguments.map(unwrap);
    const count = this.lengthOfShape(shape);
    const isArrow = ts.isArrowFunction(mapper) && mapper.parameters.length === 2;
    const isNamed = isArrow && ts.isIdentifier(mapper.parameters[1].name);
    if (count === null || !isNamed) {
      return null;
    }
    const parameter = mapper.parameters[1].name.text;
    const rows = [];
    for (let index = 0; index < count; index++) {
      const known = new Map([[parameter, index]]);
      const row = this.builtRowText(mapper.body, known);
      if (row === null) {
        return null;
      }
      rows.push(row);
    }
    const text = `[${rows.join(', ')}]`;
    const file = ts.createSourceFile('built-rows.ts', text, ts.ScriptTarget.Latest, true);
    const [statement] = file.statements;
    return statement.expression.elements;
  }

  builtRowText(body, known) {
    const inner = unwrap(body);
    if (ts.isObjectLiteralExpression(inner)) {
      return this.builtObjectText(inner, known);
    }
    if (!ts.isBlock(inner)) {
      return null;
    }
    const locals = new Map(known);
    for (const statement of inner.statements) {
      const isReturn = ts.isReturnStatement(statement) && statement.expression !== undefined;
      if (isReturn) {
        const returned = unwrap(statement.expression);
        if (!ts.isObjectLiteralExpression(returned)) {
          return null;
        }
        return this.builtObjectText(returned, locals);
      }
      const declaration = singleConstDeclaration(statement);
      if (declaration === null) {
        return null;
      }
      const number = this.knownTerm(unwrap(declaration.initializer), locals);
      if (!Number.isFinite(number)) {
        return null;
      }
      locals.set(declaration.name.text, number);
    }
    return null;
  }

  builtObjectText(object, known) {
    const fields = [];
    for (const property of object.properties) {
      const isAssigned = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      const isShorthand = ts.isShorthandPropertyAssignment(property);
      if (!isAssigned && !isShorthand) {
        return null;
      }
      let valueNode = property.name;
      if (isAssigned) {
        valueNode = unwrap(property.initializer);
      }
      const value = this.builtValueText(valueNode, known);
      if (value === null) {
        return null;
      }
      fields.push(`${property.name.text}: ${value}`);
    }
    return `{ ${fields.join(', ')} }`;
  }

  builtValueText(node, known) {
    const isText = ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node);
    if (isText) {
      return JSON.stringify(node.text);
    }
    if (ts.isTemplateExpression(node)) {
      let text = node.head.text;
      for (const span of node.templateSpans) {
        const number = this.knownTerm(unwrap(span.expression), known);
        if (!Number.isFinite(number)) {
          return null;
        }
        text += String(number);
        text += span.literal.text;
      }
      return JSON.stringify(text);
    }
    const number = this.knownTerm(node, known);
    if (!Number.isFinite(number)) {
      return null;
    }
    return String(number);
  }

  charsSource(node) {
    const isCall = ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression);
    if (!isCall) {
      return null;
    }
    const callee = node.expression;
    const isArrayFrom =
      ts.isIdentifier(callee.expression) && callee.expression.text === 'Array' && callee.name.text === 'from';
    if (!isArrayFrom) {
      return null;
    }
    const [argument] = node.arguments;
    const hasOneArgument = node.arguments.length === 1 && ts.isIdentifier(argument);
    if (!hasOneArgument) {
      return null;
    }
    const binding = this.scope.get(argument.text);
    const isTextConstant = binding !== undefined && binding.kind === 'const' && binding.type === 'str';
    if (!isTextConstant) {
      return null;
    }
    return binding.rust;
  }

  textRecordOf(node, typeNode, isExported, name) {
    const isPlainObject = ts.isObjectLiteralExpression(node) && typeNode === undefined && !isExported;
    if (!isPlainObject) {
      return null;
    }
    const texts = new Map();
    for (const property of node.properties) {
      const isAssignment = ts.isPropertyAssignment(property);
      if (!isAssignment) {
        return null;
      }
      const key = property.name.text;
      const initial = unwrap(property.initializer);
      const isText = key !== undefined && ts.isStringLiteral(initial);
      if (!isText) {
        return null;
      }
      texts.set(key, initial.text);
    }
    const union = this.unionKeyedBy(texts);
    if (union === null) {
      return null;
    }
    return { kind: 'text-record', name, rust: snake(name), union, texts };
  }

  partLabelsOf(node, typeNode) {
    const isRecord = typeNode !== undefined && ts.isTypeReferenceNode(typeNode) && typeNode.typeName.getText(this.source) === 'Record';
    const hasTwoTypes = isRecord && typeNode.typeArguments?.length === 2;
    if (!hasTwoTypes) {
      return null;
    }
    const [keyType, valueType] = typeNode.typeArguments;
    const isTextValue = valueType.kind === K.StringKeyword;
    const isNamedKey = ts.isTypeReferenceNode(keyType) && ts.isIdentifier(keyType.typeName);
    if (!isTextValue || !isNamedKey) {
      return null;
    }
    const enumType = this.scope.get(keyType.typeName.text);
    const hasLabels = enumType !== undefined && enumType.labels !== undefined;
    const isObject = ts.isObjectLiteralExpression(node);
    if (!hasLabels || !isObject) {
      return null;
    }
    const texts = new Map();
    for (const property of node.properties) {
      const isAssignment = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      if (!isAssignment) {
        return null;
      }
      const initial = unwrap(property.initializer);
      if (!ts.isStringLiteral(initial)) {
        return null;
      }
      texts.set(property.name.text, initial.text);
    }
    const { struct, keys } = enumType.labels;
    const coversKeys = keys.every((key) => texts.has(key));
    if (!coversKeys) {
      return null;
    }
    this.useItem(enumType.row.path, struct);
    const values = keys.map((key) => rustString(texts.get(key)));
    return { kind: 'field', code: `${struct}::new(${values.join(', ')})`, type: `struct:${struct}` };
  }

  unionKeyedBy(texts) {
    for (const binding of this.scope.names.values()) {
      const isUnion = binding.kind === 'union-type';
      if (!isUnion) {
        continue;
      }
      const sameCount = binding.values.length === texts.size;
      const coversKeys = binding.values.every((text) => texts.has(text));
      const isKeyedByIt = sameCount && coversKeys;
      if (isKeyedByIt) {
        return binding;
      }
    }
    return null;
  }

  textRecordProp(binding, name, prop, initializer, context) {
    const isExpression = initializer !== undefined && ts.isJsxExpression(initializer) && initializer.expression !== undefined;
    if (!isExpression) {
      return null;
    }
    const access = unwrap(initializer.expression);
    if (!ts.isElementAccessExpression(access)) {
      return null;
    }
    const record = this.textRecordBinding(access.expression, context);
    if (record === null) {
      return null;
    }
    const key = this.textRecordKey(record, access.argumentExpression, context);
    const enumName = key.type.slice('enum:'.length);
    const enumType = this.enums.get(enumName);
    const arms = [];
    for (const [text, variant] of Object.entries(enumType.variants)) {
      const propText = record.texts.get(text);
      const propVariant = prop.values[propText];
      if (propVariant === undefined) {
        skip(`${record.name} gives ${name}='${propText}' on ${binding.rust}`);
      }
      arms.push(`        ${enumName}::${variant} => ${prop.enum}::${propVariant},`);
    }
    this.useEnum(binding, prop);
    const helperName = `${record.rust}_of`;
    const parameter = snake(enumName);
    const code = [
      `fn ${helperName}(${parameter}: ${enumName}) -> ${prop.enum} {`,
      `    match ${parameter} {`,
      ...arms,
      '    }',
      '}',
    ].join('\n');
    this.addHelper(helperName, code);
    const call = `${helperName}(${key.code})`;
    return { kind: 'enum', rust: prop.rust, code: call, isCall: true };
  }

  enumText(item) {
    const enumName = item.type.slice('enum:'.length);
    const enumType = this.enums.get(enumName);
    if (enumType === undefined) {
      skip(`${enumName} written as text`);
    }
    const parameter = snake(enumName);
    const helperName = `${parameter}_text`;
    const enumModule = this.enumModules.get(enumName);
    const isImported = enumModule !== undefined;
    if (isImported) {
      this.useItem(enumModule, enumName);
    }
    const arms = [];
    for (const [text, variant] of Object.entries(enumType.variants)) {
      arms.push(`        ${enumName}::${variant} => ${rustString(text)},`);
    }
    const code = [
      `fn ${helperName}(${parameter}: ${enumName}) -> &'static str {`,
      `    match ${parameter} {`,
      ...arms,
      '    }',
      '}',
    ].join('\n');
    this.addHelper(helperName, code);
    return value(`${helperName}(${item.code})`, 'str', 9, item.reads);
  }

  textRecordBinding(node, context) {
    const target = unwrap(node);
    if (!ts.isIdentifier(target)) {
      return null;
    }
    const binding = context.scope.get(target.text);
    const isRecord = binding !== undefined && binding.kind === 'text-record';
    if (!isRecord) {
      return null;
    }
    return binding;
  }

  textRecordKey(record, node, context) {
    const key = this.expression(node, context);
    const enumType = this.enumOfType(record.union);
    const isKey = key.type === `enum:${enumType.name}`;
    if (!isKey) {
      skip(`${record.name} read by a ${key.type}`);
    }
    const followsState = key.reads.length > 0;
    if (followsState) {
      skip(`${record.name} read by state`);
    }
    return key;
  }

  numberFormatOf(node, name) {
    const isNew = ts.isNewExpression(node);
    if (!isNew) {
      return null;
    }
    const callee = unwrap(node.expression);
    const isIntl = ts.isPropertyAccessExpression(callee) && ts.isIdentifier(callee.expression) && callee.expression.text === 'Intl';
    const isNumberFormat = isIntl && callee.name.text === 'NumberFormat';
    if (!isNumberFormat) {
      return null;
    }
    const args = node.arguments ?? [];
    const [localeNode, optionsNode] = args;
    const hasLocaleText = localeNode !== undefined && ts.isStringLiteral(localeNode);
    if (!hasLocaleText) {
      skip(`number format ${name} without a locale text`);
    }
    const locale = NUMBER_LOCALES[localeNode.text];
    if (locale === undefined) {
      skip(`number format ${name} in the locale ${localeNode.text}`);
    }
    const options = this.numberFormatOptionsOf(optionsNode);
    if (options !== null) {
      return { kind: 'number-format', rust: snake(name), name, locale, fields: options.fields, options };
    }
    const fields = this.numberFormatFields(optionsNode, name);
    return { kind: 'number-format', rust: snake(name), name, locale, fields, options: null };
  }

  numberFormatOptionsOf(node) {
    if (node === undefined) {
      return null;
    }
    const inner = unwrap(node);
    if (!ts.isIdentifier(inner)) {
      return null;
    }
    const binding = this.scope.get(inner.text);
    const isOptions = binding !== undefined && binding.kind === 'number-format-options';
    if (!isOptions) {
      return null;
    }
    return binding;
  }

  builtNumberFormat(node, context) {
    const call = unwrap(node);
    const isNamedCall = call !== undefined && ts.isCallExpression(call) && ts.isIdentifier(call.expression);
    if (!isNamedCall) {
      return null;
    }
    const binding = context.scope.get(call.expression.text);
    const isFunction = binding !== undefined && binding.kind === 'fn' && binding.node !== undefined;
    if (!isFunction) {
      return null;
    }
    const statements = binding.node.body?.statements ?? [];
    const [only] = statements;
    const returnsObject = statements.length === 1 && ts.isReturnStatement(only) && only.expression !== undefined && ts.isObjectLiteralExpression(unwrap(only.expression));
    if (!returnsObject) {
      return null;
    }
    const parameters = binding.node.parameters.map((parameter) => parameter.name.getText(this.source));
    const fields = [];
    const reads = [];
    for (const property of unwrap(only.expression).properties) {
      const isAssignment = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      if (!isAssignment) {
        skip(`${binding.rust} returns options that are not plain fields`);
      }
      const field = DIGIT_OPTIONS[property.name.text];
      if (field === undefined) {
        skip(`${binding.rust} returns the option ${property.name.text}`);
      }
      const digits = this.digitOption(property.initializer, parameters, call.arguments, context, reads);
      fields.push(`${field}: Some(${digits})`);
    }
    this.useCrate('number_format::NumberFormatOptions');
    const code = `NumberFormatOptions { ${fields.join(', ')}, ..NumberFormatOptions::new() }`;
    return value(code, 'number-format-options', 9, reads);
  }

  digitOption(node, parameters, args, context, reads) {
    const inner = unwrap(node);
    const isLiteral = ts.isNumericLiteral(inner);
    if (isLiteral) {
      return inner.text;
    }
    const index = parameters.indexOf(inner.getText(this.source));
    const isParameter = ts.isIdentifier(inner) && index >= 0 && index < args.length;
    if (!isParameter) {
      skip(`number format digits from ${kindName(inner)}`);
    }
    const item = this.expression(args[index], context);
    reads.push(...item.reads);
    return `u8::try_from(${item.code}).unwrap_or_default()`;
  }

  useNumberFormatOptions(binding) {
    this.useCrate('number_format::NumberFormatOptions');
    for (const field of binding.fields) {
      for (const enumName of enumsOfField(field)) {
        this.useCrate(`number_format::${enumName}`);
      }
    }
    this.addHelper(binding.rust, numberFormatOptionsConstant(binding));
  }

  numberFormatFields(node, name) {
    if (node === undefined) {
      return [];
    }
    const options = unwrap(node);
    if (!ts.isObjectLiteralExpression(options)) {
      skip(`number format ${name} with options ${kindName(options)}`);
    }
    const texts = {};
    const fields = [];
    for (const property of options.properties) {
      const isAssignment = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      if (!isAssignment) {
        skip(`number format ${name} with a computed option`);
      }
      const key = property.name.text;
      const initial = unwrap(property.initializer);
      const digitField = NUMBER_FORMAT_DIGITS[key];
      if (digitField !== undefined) {
        const isDigits = ts.isNumericLiteral(initial);
        if (!isDigits) {
          skip(`number format ${name}: ${key} is not a number`);
        }
        fields.push(`${digitField}: Some(${initial.text}),`);
        continue;
      }
      if (key === 'useGrouping') {
        fields.push(`use_grouping: ${this.groupingOf(initial, name)},`);
        continue;
      }
      const isText = ts.isStringLiteral(initial);
      if (!isText) {
        skip(`number format ${name}: ${key} is not a text`);
      }
      texts[key] = initial.text;
      const choice = NUMBER_FORMAT_CHOICES[key];
      if (choice !== undefined) {
        const variant = choice.variants[initial.text];
        if (variant === undefined) {
          skip(`number format ${name}: ${key} '${initial.text}'`);
        }
        fields.push(`${choice.field}: ${variant},`);
        continue;
      }
      const isStyleOption = key === 'style' || key === 'currency' || key === 'unit';
      if (!isStyleOption) {
        skip(`number format ${name}: the option ${key}`);
      }
    }
    const style = this.numberStyleOf(texts, name);
    if (style !== null) {
      fields.unshift(`style: ${style},`);
    }
    return fields;
  }

  groupingOf(node, name) {
    if (node.kind === K.FalseKeyword) {
      return 'Grouping::Off';
    }
    if (node.kind === K.TrueKeyword) {
      return 'Grouping::Always';
    }
    const isText = ts.isStringLiteral(node);
    if (!isText) {
      skip(`number format ${name}: useGrouping ${node.getText()}`);
    }
    const variant = GROUPINGS[node.text];
    if (variant === undefined) {
      skip(`number format ${name}: useGrouping ${node.getText()}`);
    }
    return variant;
  }

  numberStyleOf(texts, name) {
    const style = texts.style ?? 'decimal';
    const hasCurrency = texts.currency !== undefined;
    const hasUnit = texts.unit !== undefined;
    if (style === 'decimal') {
      if (hasCurrency) {
        skip(`number format ${name}: a currency without its style`);
      }
      if (hasUnit) {
        skip(`number format ${name}: a unit without its style`);
      }
      return null;
    }
    if (hasUnit && style !== 'unit') {
      skip(`number format ${name}: a unit without its style`);
    }
    if (style === 'percent') {
      return 'NumberStyle::Percent';
    }
    if (style === 'unit') {
      const unit = NUMBER_UNITS[texts.unit];
      if (unit === undefined) {
        skip(`number format ${name}: unit ${texts.unit}`);
      }
      return `NumberStyle::Unit(MeasureUnit::${unit})`;
    }
    if (style !== 'currency') {
      skip(`number format ${name}: style '${style}'`);
    }
    const currency = NUMBER_CURRENCIES[texts.currency];
    if (currency === undefined) {
      skip(`number format ${name}: currency ${texts.currency}`);
    }
    return `NumberStyle::Currency(Currency::${currency})`;
  }

  numberFormatCall(binding, args, context) {
    const hasOneArgument = args.length === 1;
    if (!hasOneArgument) {
      skip(`${binding.name}.format with ${args.length} arguments`);
    }
    const item = this.expression(args[0], context);
    const isNumeric = isNumber(item.type);
    if (!isNumeric) {
      skip(`${binding.name}.format of a ${item.type}`);
    }
    this.useCrate('number_format::NumberFormat');
    this.useCrate('number_format::NumberFormatOptions');
    this.useCrate('number_format::NumberLocale');
    for (const field of binding.fields) {
      for (const enumName of enumsOfField(field)) {
        this.useCrate(`number_format::${enumName}`);
      }
    }
    if (binding.options !== null) {
      this.useNumberFormatOptions(binding.options);
    }
    this.addHelper(binding.rust, numberFormatHelper(binding));
    const float = this.floatLiteral(item);
    return value(`${binding.rust}(${float.code})`, 'String', 9, item.reads);
  }

  literalConstant(node) {
    if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) {
      return { code: rustString(node.text), type: 'str', literal: node.text };
    }
    const number = this.numberLiteral(node);
    if (number !== null) {
      return number;
    }
    if (node.kind === K.TrueKeyword || node.kind === K.FalseKeyword) {
      return { code: booleanText(node), type: 'bool' };
    }
    const joined = this.joinedClasses(node);
    if (joined !== null) {
      return { code: joined.code, type: 'str', literal: joined.text };
    }
    const merged = this.mergedConstant(node);
    if (merged !== null) {
      return { code: rustString(merged), type: 'str', literal: merged };
    }
    const filled = this.filledTemplate(node);
    if (filled !== null) {
      return { code: rustString(filled), type: 'str', literal: filled };
    }
    const workedOut = this.constantArithmetic(node, 'i32');
    if (workedOut !== null) {
      return workedOut;
    }
    return this.constantRead(node);
  }

  constantRead(node) {
    const isPath = ts.isElementAccessExpression(node) || ts.isPropertyAccessExpression(node);
    if (!isPath) {
      return null;
    }
    const path = this.constantPath(node);
    if (path === null) {
      return null;
    }
    const isScalar = SCALAR_CONSTANT_TYPES.has(path.type);
    if (!isScalar) {
      return null;
    }
    this.useConstant(path.binding);
    return { code: path.code, type: path.type };
  }

  constantRowOf(node) {
    if (!ts.isElementAccessExpression(node)) {
      return null;
    }
    const path = this.constantPath(node);
    if (path === null) {
      return null;
    }
    const isRow = path.type.startsWith('struct:');
    const isLocal = path.binding.row === undefined;
    const isLocalRow = isRow && isLocal;
    if (!isLocalRow) {
      return null;
    }
    const struct = path.type.slice('struct:'.length);
    return { code: path.code, type: path.type, struct, binding: path.binding };
  }

  constantPath(node) {
    if (ts.isIdentifier(node)) {
      const binding = this.scope.get(node.text);
      const isConstant = binding !== undefined && binding.kind === 'const';
      if (!isConstant) {
        return null;
      }
      return { code: binding.rust, type: binding.type, binding };
    }
    if (ts.isElementAccessExpression(node)) {
      const index = unwrap(node.argumentExpression);
      const isWholeIndex = ts.isNumericLiteral(index) && /^[0-9]+$/.test(index.text);
      if (!isWholeIndex) {
        return null;
      }
      const base = this.constantPath(unwrap(node.expression));
      const isRows = base !== null && base.type.startsWith('array:');
      if (!isRows) {
        return null;
      }
      const type = base.type.slice('array:'.length);
      return { code: `${base.code}[${index.text}]`, type, binding: base.binding };
    }
    if (ts.isPropertyAccessExpression(node)) {
      const base = this.constantPath(unwrap(node.expression));
      const isRow = base !== null && base.type.startsWith('struct:');
      if (!isRow) {
        return null;
      }
      const structName = base.type.slice('struct:'.length);
      const fields = this.structs.get(structName);
      const field = fields?.get(node.name.text);
      if (field === undefined) {
        return null;
      }
      field.isRead = true;
      return { code: `${base.code}.${field.rust}`, type: field.type, binding: base.binding };
    }
    return null;
  }

  constantArithmetic(node, wholeType) {
    const term = this.constantTerm(node, wholeType);
    if (term === null) {
      return null;
    }
    const isWhole = term.type !== 'f64';
    let type = 'f64';
    if (isWhole) {
      type = wholeType;
    }
    const code = constantOperand(term, type);
    return { code, type, number: term.number, isArithmetic: true };
  }

  constantTerm(node, wholeType) {
    if (ts.isParenthesizedExpression(node)) {
      const inner = this.constantTerm(node.expression, wholeType);
      if (inner === null) {
        return null;
      }
      return { ...inner, code: `(${inner.code})`, precedence: 9 };
    }
    const literal = this.numberLiteral(node);
    if (literal !== null) {
      return { code: literal.code, type: literal.type, number: literal.number, precedence: 9, isLiteral: true };
    }
    if (ts.isIdentifier(node)) {
      return this.constantName(node.text);
    }
    const isAccess = ts.isPropertyAccessExpression(node) && ts.isIdentifier(node.expression);
    const isLength = isAccess && node.name.text === 'length';
    if (isLength) {
      return this.constantLength(node.expression.text);
    }
    const isPi = isAccess && node.expression.text === 'Math' && node.name.text === 'PI';
    if (isPi) {
      return { code: 'std::f64::consts::PI', type: 'f64', number: Math.PI, precedence: 9 };
    }
    if (!ts.isBinaryExpression(node)) {
      return null;
    }
    const operator = ARITHMETIC_OPERATORS[node.operatorToken.kind];
    if (operator === undefined) {
      return null;
    }
    const left = this.constantTerm(node.left, wholeType);
    const right = this.constantTerm(node.right, wholeType);
    const isEitherUnknown = left === null || right === null;
    if (isEitherUnknown) {
      return null;
    }
    const number = workedOutNumber(left.number, operator, right.number);
    const areWhole = left.type !== 'f64' && right.type !== 'f64';
    const isDivision = operator === '/';
    const isExactDivision = isDivision && Number.isInteger(number);
    const keepsWhole = !isDivision || isExactDivision;
    const isWholeResult = areWhole && keepsWhole;
    let type = 'f64';
    if (isWholeResult) {
      type = wholeType;
    }
    const leftCode = constantOperand(left, type);
    const rightCode = constantOperand(right, type);
    const code = `${leftCode} ${operator} ${rightCode}`;
    return { code, type, number, precedence: PRECEDENCE[operator] };
  }

  constantName(name) {
    const binding = this.scope.get(name);
    const isConstant = binding !== undefined && binding.kind === 'const';
    const isDelay = isConstant && binding.type === 'u64';
    const isNumberType = isConstant && isNumber(binding.type);
    const isNumberConstant = isNumberType || isDelay;
    if (!isNumberConstant) {
      return null;
    }
    return { code: binding.rust, type: binding.type, number: binding.number, precedence: 9 };
  }

  constantLength(name) {
    const binding = this.scope.get(name);
    const isConstant = binding !== undefined && binding.kind === 'const';
    const isArray = isConstant && binding.type.startsWith('array:');
    if (!isArray) {
      return null;
    }
    return { code: `${binding.rust}.len()`, type: 'usize', number: binding.length, precedence: 9 };
  }

  filledTemplate(node) {
    if (!ts.isTemplateExpression(node)) {
      return null;
    }
    let text = node.head.text;
    for (const span of node.templateSpans) {
      const known = this.knownText(span.expression);
      if (known === null) {
        return null;
      }
      text += known;
      text += span.literal.text;
    }
    return text;
  }

  mergedConstant(node) {
    const isCn = ts.isCallExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === 'cn';
    if (!isCn) {
      return null;
    }
    const texts = [];
    for (const argument of node.arguments) {
      const text = this.knownText(argument);
      if (text === null) {
        skip('cn of something else than known texts in a module constant');
      }
      texts.push(text);
    }
    return mergedClasses(texts);
  }

  knownText(node) {
    const isLiteral = ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node);
    if (isLiteral) {
      return node.text;
    }
    if (!ts.isIdentifier(node)) {
      return null;
    }
    const binding = this.scope.get(node.text);
    const isKnownNumber = binding !== undefined && binding.kind === 'const' && isNumber(binding.type) && typeof binding.number === 'number';
    if (isKnownNumber) {
      return String(binding.number);
    }
    const isTextConstant = binding !== undefined && binding.kind === 'const' && binding.type === 'str';
    if (!isTextConstant) {
      return null;
    }
    return binding.literal ?? null;
  }

  foldedTemplate(node) {
    if (!ts.isTemplateExpression(node)) {
      return null;
    }
    let text = node.head.text;
    for (const span of node.templateSpans) {
      const part = this.knownPart(unwrap(span.expression));
      if (part === null) {
        return null;
      }
      text = `${text}${part}${span.literal.text}`;
    }
    return text;
  }

  knownPart(node) {
    const known = this.knownText(node);
    if (known !== null) {
      return known;
    }
    const isLength = ts.isPropertyAccessExpression(node) && node.name.text === 'length' && ts.isIdentifier(node.expression);
    if (!isLength) {
      return null;
    }
    const binding = this.scope.get(node.expression.text);
    const hasLength = binding !== undefined && binding.kind === 'const' && Number.isInteger(binding.length);
    if (!hasLength) {
      return null;
    }
    return String(binding.length);
  }

  numberLiteral(node) {
    const inner = unwrap(node);
    if (ts.isNumericLiteral(inner)) {
      return this.numberText(inner.text, '');
    }
    const isNegative =
      ts.isPrefixUnaryExpression(inner) && inner.operator === K.MinusToken && ts.isNumericLiteral(inner.operand);
    if (isNegative) {
      return this.numberText(inner.operand.text, '-');
    }
    return null;
  }

  numberText(text, sign) {
    const plain = text.replaceAll('_', '');
    const isInteger = /^[0-9]+$/.test(plain);
    if (isInteger) {
      return { code: `${sign}${plain}`, type: 'i32', number: Number(`${sign}${plain}`) };
    }
    const isDecimal = /^[0-9]*\.[0-9]+$|^[0-9]+\.[0-9]*$/.test(plain);
    if (!isDecimal) {
      skip(`number literal ${text}`);
    }
    let decimal = plain;
    if (decimal.startsWith('.')) {
      decimal = `0${decimal}`;
    }
    if (decimal.endsWith('.')) {
      decimal = `${decimal}0`;
    }
    return { code: `${sign}${decimal}`, type: 'f64', number: Number(`${sign}${decimal}`) };
  }

  joinedClasses(node) {
    const isJoin =
      ts.isCallExpression(node) &&
      ts.isPropertyAccessExpression(node.expression) &&
      node.expression.name.text === 'join' &&
      ts.isArrayLiteralExpression(unwrap(node.expression.expression));
    if (!isJoin) {
      return null;
    }
    const [separatorNode] = node.arguments;
    const isSpace = node.arguments.length === 1 && ts.isStringLiteral(separatorNode) && separatorNode.text === ' ';
    if (!isSpace) {
      skip('join with another separator than a space');
    }
    const elements = unwrap(node.expression.expression).elements;
    const parts = [];
    for (const element of elements) {
      const isLiteral = ts.isStringLiteral(element) || ts.isNoSubstitutionTemplateLiteral(element);
      if (isLiteral) {
        parts.push({ literal: element.text });
        continue;
      }
      if (ts.isIdentifier(element)) {
        const binding = this.scope.get(element.text);
        const isTextConstant = binding !== undefined && binding.kind === 'const' && binding.type === 'str';
        const hasLiteral = isTextConstant && binding.literal !== undefined;
        if (hasLiteral) {
          parts.push({ literal: binding.literal });
          continue;
        }
        if (isTextConstant) {
          skip('join of class constants');
        }
      }
      skip('join of something else than class strings');
    }
    const pieces = [];
    for (let index = 0; index < parts.length; index++) {
      const isLast = index === parts.length - 1;
      let separator = ' ';
      if (isLast) {
        separator = '';
      }
      pieces.push(rustString(`${parts[index].literal}${separator}`));
    }
    const texts = parts.map((part) => part.literal);
    const text = texts.join(' ');
    if (pieces.length === 1) {
      return { code: pieces[0], text };
    }
    return { code: `concat!(\n    ${pieces.join(',\n    ')},\n)`, text };
  }

  collectArray(name, rust, node, order, typeNode, isExported = false) {
    const elements = node.elements;
    if (elements.length === 0) {
      skip(`empty module array ${name}`);
    }
    const areObjects = elements.every((element) => ts.isObjectLiteralExpression(unwrap(element)));
    if (areObjects) {
      const declared = this.declaredRowStruct(typeNode, name);
      if (declared !== null) {
        this.collectDeclaredRows(name, rust, elements, order, declared, isExported);
        return;
      }
      this.collectStructArray(name, rust, elements, order, isExported);
      return;
    }
    const areTexts = elements.every((element) => ts.isStringLiteral(element) || ts.isNoSubstitutionTemplateLiteral(element));
    const listUnion = this.listUnions?.get(name);
    if (areTexts && listUnion !== undefined) {
      this.collectVariantList(name, rust, elements, order, listUnion, isExported);
      return;
    }
    let declaredItem = null;
    const isArrayType = typeNode !== undefined && ts.isArrayTypeNode(typeNode);
    if (isArrayType) {
      declaredItem = this.declaredEnum(typeNode.elementType);
    }
    const isDeclaredEnumList = areTexts && declaredItem !== null;
    if (isDeclaredEnumList) {
      this.collectDeclaredEnumList(name, rust, elements, order, declaredItem, isExported);
      return;
    }
    if (areTexts) {
      const texts = elements.map((element) => rustString(element.text));
      const count = elements.length;
      if (isExported) {
        const binding = { kind: 'const', rust, type: 'array:str', length: count, isSlice: true };
        this.scope.set(name, binding);
        this.items.push({ order, code: `pub const ${rust}: &[&str] = &[${texts.join(', ')}];` });
        this.exportConstant(name, binding, isExported);
        return;
      }
      this.scope.set(name, { kind: 'const', rust, type: 'array:str', length: count });
      this.items.push({ order, code: `const ${rust}: [&str; ${count}] = [${texts.join(', ')}];` });
      return;
    }
    const areSpreads = elements.every((element) => ts.isSpreadElement(element));
    if (areSpreads) {
      this.collectChain(name, elements, isExported);
      return;
    }
    const areNumbers = elements.every((element) => this.numberLiteral(element) !== null);
    if (areNumbers) {
      this.collectNumbers(name, rust, elements, order, isExported);
      return;
    }
    const named = this.namedElementsOf(elements);
    if (named !== null) {
      this.collectNamedElements(name, rust, named, order, isExported);
      return;
    }
    skip(`module array ${name} of mixed values`);
  }

  collectDeclaredEnumList(name, rust, elements, order, enumType, isExported) {
    const variants = [];
    for (const element of elements) {
      const variant = enumType.variants[element.text];
      if (variant === undefined) {
        skip(`${name} lists ${element.text}, no ${enumType.name}`);
      }
      variants.push(`${enumType.name}::${variant}`);
    }
    const count = elements.length;
    if (isExported) {
      const binding = { kind: 'const', rust, type: `array:enum:${enumType.name}`, length: count, isSlice: true };
      this.scope.set(name, binding);
      this.items.push({ order, code: `pub const ${rust}: &[${enumType.name}] = &[${variants.join(', ')}];` });
      this.exportConstant(name, binding, isExported);
      return;
    }
    this.scope.set(name, { kind: 'const', rust, type: `array:enum:${enumType.name}`, length: count });
    this.items.push({ order, code: `const ${rust}: [${enumType.name}; ${count}] = [${variants.join(', ')}];` });
  }

  collectVariantList(name, rust, elements, order, union, isExported) {
    if (isExported) {
      skip(`exports ${name}, the entries of the union ${union.rust}`);
    }
    const enumType = this.enumOfType(union);
    const variants = elements.map((element) => `${enumType.name}::${enumType.variants[element.text]}`);
    const count = elements.length;
    this.scope.set(name, { kind: 'const', rust, type: `array:enum:${enumType.name}`, length: count });
    this.items.push({ order, code: `const ${rust}: [${enumType.name}; ${count}] = [${variants.join(', ')}];` });
  }

  collectNumbers(name, rust, elements, order, isExported) {
    const areCounts = elements.every(isCountLiteral);
    let type = 'f64';
    let codes = null;
    if (areCounts) {
      type = 'usize';
      codes = elements.map((element) => element.text);
    } else {
      const owner = { rust };
      codes = elements.map((element) => this.numberLiteralCode(owner, name, element));
    }
    const count = elements.length;
    const binding = { kind: 'const', rust, type: `array:${type}`, length: count };
    if (areCounts) {
      binding.values = codes.map(Number);
    }
    this.scope.set(name, binding);
    const list = codes.join(', ');
    if (!isExported) {
      this.items.push({ order, code: `const ${rust}: [${type}; ${count}] = [${list}];` });
      return;
    }
    binding.isSlice = true;
    this.items.push({ order, code: `pub const ${rust}: &[${type}] = &[${list}];` });
    this.exportConstant(name, binding, isExported);
  }

  namedElementsOf(elements) {
    const bindings = [];
    for (const element of elements) {
      const inner = unwrap(element);
      if (!ts.isIdentifier(inner)) {
        return null;
      }
      const binding = this.scope.get(inner.text);
      const isConstant = binding !== undefined && binding.kind === 'const';
      if (!isConstant) {
        return null;
      }
      const isBorrowed = binding.isRef === true;
      if (isBorrowed) {
        return null;
      }
      bindings.push(binding);
    }
    const types = new Set(bindings.map((binding) => binding.type));
    if (types.size !== 1) {
      return null;
    }
    const [type] = types;
    const isRow = type.startsWith('struct:');
    const isText = type === 'str';
    const isNamedType = isRow || isText;
    if (!isNamedType) {
      return null;
    }
    return { type, bindings };
  }

  collectNamedElements(name, rust, named, order, isExported) {
    for (const element of named.bindings) {
      this.useConstant(element);
    }
    const names = named.bindings.map((element) => element.rust);
    const binding = { kind: 'const', rust, type: `array:${named.type}`, length: names.length, isSlice: true };
    const isRow = named.type.startsWith('struct:');
    if (isRow) {
      binding.struct = named.type.slice('struct:'.length);
    }
    this.scope.set(name, binding);
    const elementType = constType(named.type);
    const visibility = visibilityOf(isExported);
    this.items.push({ order, code: `${visibility}const ${rust}: &[${elementType}] = &[${names.join(', ')}];` });
    this.exportConstant(name, binding, isExported);
  }

  collectChain(name, elements, isExported) {
    if (isExported) {
      skip(`exports the joined array ${name}`);
    }
    const parts = [];
    for (const element of elements) {
      const inner = unwrap(element.expression);
      if (!ts.isIdentifier(inner)) {
        skip(`${name} spreads ${kindName(inner)}`);
      }
      const binding = this.scope.get(inner.text);
      const isRows = binding !== undefined && binding.kind === 'const' && binding.type.startsWith('array:struct:');
      if (!isRows) {
        skip(`${name} spreads ${inner.text}, which holds no rows`);
      }
      parts.push(binding);
    }
    const [first] = parts;
    const isSameRow = parts.every((part) => part.type === first.type);
    if (!isSameRow) {
      skip(`${name} joins rows of different types`);
    }
    this.scope.set(name, { kind: 'chain', parts, type: first.type, struct: first.struct, row: first.row });
  }

  collectDeclaredRows(name, rust, elements, order, structName, isExported) {
    const rowLines = [];
    for (const element of elements) {
      const code = this.structValue(structName, unwrap(element), name);
      rowLines.push(`    ${code},`);
    }
    const binding = { kind: 'const', rust, type: `array:struct:${structName}`, struct: structName, isSlice: true };
    this.scope.set(name, binding);
    const visibility = visibilityOf(isExported);
    const code = `${visibility}const ${rust}: &[${structName}] = &[\n${rowLines.join('\n')}\n];`;
    this.items.push({ order, code });
    this.exportConstant(name, binding, isExported);
  }

  collectStructArray(name, rust, elements, order, isExported = false) {
    const structName = singularPascal(name);
    const clash = this.scope.get(structName);
    if (clash !== undefined) {
      skip(`struct name ${structName} is taken`);
    }
    const fields = new Map();
    const rows = [];
    for (const element of elements) {
      const object = unwrap(element);
      const row = new Map();
      for (const property of object.properties) {
        const isPlain = ts.isPropertyAssignment(property) || ts.isShorthandPropertyAssignment(property);
        if (!isPlain) {
          skip(`object in ${name} with ${kindName(property)}`);
        }
        const key = property.name.text;
        if (key === undefined) {
          skip(`object in ${name} with a computed key`);
        }
        let valueNode = property.initializer;
        if (ts.isShorthandPropertyAssignment(property)) {
          valueNode = property.name;
        }
        const field = this.fieldValue(valueNode, `${name}.${key}`);
        row.set(key, field);
        const known = fields.get(key);
        if (known === undefined) {
          fields.set(key, field.type);
          continue;
        }
        const merged = this.mergeFieldTypes(known, field.type, `${name}.${key}`);
        fields.set(key, merged);
      }
      rows.push(row);
    }
    for (const row of rows) {
      for (const key of fields.keys()) {
        if (!row.has(key)) {
          skip(`objects of ${name} have different keys`);
        }
      }
    }
    const fieldTypes = new Map();
    for (const [key, inferred] of fields) {
      const fieldName = localName(key);
      let type = inferred;
      const isCount = inferred === 'i32' && this.passesAsCount(key);
      if (isCount) {
        type = 'usize';
      }
      const isStep = inferred === 'i32' && this.passesAsCount(key, 'u32');
      if (isStep) {
        type = 'u32';
      }
      fieldTypes.set(key, { rust: fieldName, type });
    }
    if (!isExported) {
      this.privateStructs.add(structName);
    }
    const rowLines = [];
    for (const row of rows) {
      const values = [];
      for (const [key, field] of row) {
        const fieldType = fieldTypes.get(key);
        const code = this.coerceConstant(field, fieldType.type);
        values.push(this.fieldInit(structName, key, `${fieldType.rust}: ${code}`));
      }
      rowLines.push(`    ${structName} { ${values.join(', ')} },`);
    }
    const count = rows.length;
    let constant = `const ${rust}: [${structName}; ${count}] = [\n${rowLines.join('\n')}\n];`;
    const binding = { kind: 'const', rust, type: `array:struct:${structName}`, struct: structName };
    if (isExported) {
      constant = `pub const ${rust}: &[${structName}] = &[\n${rowLines.join('\n')}\n];`;
      binding.isSlice = true;
    }
    this.structs.set(structName, fieldTypes);
    this.scope.set(name, binding);
    const struct = { name: structName, fieldTypes, isPublic: isExported };
    this.items.push({ order, struct, code: constant });
    this.exportConstant(name, binding, isExported);
  }

  mergeFieldTypes(known, next, owner) {
    if (known === next) {
      return known;
    }
    const areNumbers = isNumber(known) && isNumber(next);
    if (areNumbers) {
      return 'f64';
    }
    skip(`${owner} holds values of different types`);
  }

  coerceConstant(field, type) {
    const isWidened = field.type === 'i32' && type === 'f64';
    if (isWidened) {
      return `${field.code}.0`;
    }
    return field.code;
  }

  fieldValue(node, owner) {
    const inner = unwrap(node);
    if (ts.isStringLiteral(inner) || ts.isNoSubstitutionTemplateLiteral(inner)) {
      return { code: rustString(inner.text), type: 'str' };
    }
    const number = this.numberLiteral(inner);
    if (number !== null) {
      return number;
    }
    if (inner.kind === K.TrueKeyword || inner.kind === K.FalseKeyword) {
      return { code: booleanText(inner), type: 'bool' };
    }
    if (ts.isIdentifier(inner)) {
      const binding = this.scope.get(inner.text);
      if (binding === undefined) {
        skip(`${owner} names ${inner.text}`);
      }
      if (binding.kind === 'icon') {
        this.useIcon(binding.rust);
        this.needsIconTypes = true;
        return { code: binding.rust, type: 'Icon' };
      }
      if (binding.kind === 'const' && !binding.type.startsWith('array')) {
        this.useConstant(binding);
        return { code: binding.rust, type: binding.type };
      }
      const isPlainComponent = binding.kind === 'component' && Object.keys(binding.props).length === 0 && binding.children !== true;
      if (isPlainComponent) {
        return this.componentField(binding);
      }
      skip(`${owner} names ${inner.text}, a ${binding.kind}`);
    }
    if (ts.isArrayLiteralExpression(inner)) {
      const areTexts = inner.elements.every((element) => ts.isStringLiteral(element));
      if (areTexts) {
        const texts = inner.elements.map((element) => rustString(element.text));
        return { code: `&[${texts.join(', ')}]`, type: 'array:str' };
      }
      const rows = this.declaredRows(node);
      if (rows !== null) {
        const type = `array:struct:${rows}`;
        const code = this.listFieldCode(`struct:${rows}`, inner, owner);
        return { code, type };
      }
    }
    if (isJsx(inner)) {
      return this.viewField(inner, owner);
    }
    skip(`${owner} holds ${kindName(inner)}`);
  }

  viewField(node, owner) {
    const path = owner.split('.').slice(1).join('_');
    const helper = this.helperName(`${snake(path)}_view`);
    const frame = new Frame([]);
    const fieldContext = { scope: new Scope(this.scope), mode: 'list', frame, returns: undefined, inLoop: true, indexName: null };
    const nodes = this.jsxNode(node, fieldContext);
    if (nodes.length !== 1) {
      skip(`${owner} draws several nodes`);
    }
    const [drawn] = nodes;
    const outerFrame = this.currentFrame;
    this.currentFrame = frame;
    const bodyLines = frame.lines.map((line) => this.indent(line, 1));
    let lines;
    let type = 'fn() -> AnyView';
    if (this.isLeptos) {
      const view = this.leptosView(drawn, 1);
      const last = view.length - 1;
      view[last] = `${view[last]}.into_any()`;
      lines = [`fn ${helper}() -> AnyView {`, ...bodyLines, ...view, '}'];
    } else {
      const tagLines = this.dioxusNode(drawn, 2);
      lines = [`fn ${helper}() -> Element {`, ...bodyLines, '    rsx! {', ...tagLines, '    }', '}'];
      type = 'fn() -> Element';
    }
    this.currentFrame = outerFrame;
    this.helpers.push(lines.join('\n'));
    return { code: helper, type };
  }

  componentField(binding) {
    const helper = `${snake(binding.rust)}_view`;
    let lines = [
      `fn ${helper}() -> AnyView {`,
      `    view! { <${binding.rust} /> }.into_any()`,
      '}',
    ];
    let type = 'fn() -> AnyView';
    if (!this.isLeptos) {
      lines = [
        `fn ${helper}() -> Element {`,
        `    rsx! { ${binding.rust} {} }`,
        '}',
      ];
      type = 'fn() -> Element';
    }
    this.addHelper(helper, lines.join('\n'));
    return { code: helper, type };
  }

  declaredEntryStruct(node) {
    const parent = node.parent;
    const isTyped = parent !== undefined && ts.isSatisfiesExpression(parent);
    if (!isTyped) {
      return null;
    }
    const typeNode = parent.type;
    const isRecord = ts.isTypeReferenceNode(typeNode) && typeNode.typeName.getText(this.source) === 'Record';
    const hasEntryType = isRecord && typeNode.typeArguments?.length === 2;
    if (!hasEntryType) {
      return null;
    }
    const entryType = typeNode.typeArguments[1];
    if (!ts.isTypeReferenceNode(entryType)) {
      return null;
    }
    const binding = this.scope.get(entryType.typeName.getText(this.source));
    const isObjectType = binding !== undefined && binding.kind === 'object-type';
    if (!isObjectType) {
      return null;
    }
    return this.structOfType(binding);
  }

  declaredRows(node) {
    let current = node;
    while (ts.isParenthesizedExpression(current)) {
      current = current.expression;
    }
    const isTyped = ts.isSatisfiesExpression(current) || ts.isAsExpression(current);
    if (!isTyped) {
      return null;
    }
    const typeNode = current.type;
    const isList = ts.isArrayTypeNode(typeNode) && ts.isTypeReferenceNode(typeNode.elementType);
    if (!isList) {
      return null;
    }
    const typeName = typeNode.elementType.typeName.getText(this.source);
    const binding = this.scope.get(typeName);
    const isObjectType = binding !== undefined && binding.kind === 'object-type';
    if (!isObjectType) {
      return null;
    }
    return this.structOfType(binding);
  }

  useConstant(binding) {
    if (binding.module !== undefined) {
      this.useItem(binding.row.path, binding.rust);
    }
  }

  collectFunction(statement) {
    const name = statement.name?.text;
    const isDefault = this.isDefault(statement);
    if (isDefault) {
      if (this.component !== null) {
        skip('two default exports');
      }
      this.component = statement;
      return;
    }
    const isExported = this.isExported(statement);
    const allowsExports = this.kind !== 'component';
    const hasBody = statement.body !== undefined;
    const isComponent = hasBody && returnsJsx(statement.body);
    const isSharedComponent = isExported && isComponent && allowsExports;
    if (isSharedComponent) {
      this.namedComponents.push(statement);
      const row = this.componentRow(statement);
      this.exports[name] = row;
      this.scope.set(name, { ...row, isLocal: true });
      return;
    }
    const exportsPlainFunction = isExported && allowsExports && !isComponent;
    if (isExported && !exportsPlainFunction) {
      skip(`exports the function ${name}`);
    }
    if (statement.body === undefined) {
      skip(`function ${name} without a body`);
    }
    if (isComponent) {
      this.namedComponents.push(statement);
      const row = this.componentRow(statement);
      this.scope.set(name, { ...row, isLocal: true });
      return;
    }
    const rust = localName(name);
    const glyph = glyphOf(statement);
    const binding = { kind: 'fn', rust, node: statement, translated: false, glyph, isExported: exportsPlainFunction };
    this.scope.set(name, binding);
    this.functions.set(name, binding);
    this.items.push({ order: statement.pos, binding });
    if (exportsPlainFunction) {
      this.exportedFunctions.push(binding);
      this.exports[name] = binding;
    }
  }

  translateFunction(binding) {
    if (binding.translated) {
      return;
    }
    if (binding.translating) {
      skip(`recursive function ${binding.rust}`);
    }
    binding.translating = true;
    const node = binding.node;
    const guardType = this.guardEnumOf(node, binding.rust);
    const scope = new Scope(this.scope);
    const params = [];
    const floatParams = binding.floatParams ?? new Set();
    for (const [index, parameter] of node.parameters.entries()) {
      if (!ts.isIdentifier(parameter.name)) {
        skip(`function ${binding.rust} takes a pattern`);
      }
      const isOptional = parameter.questionToken !== undefined || parameter.initializer !== undefined;
      if (isOptional) {
        skip(`function ${binding.rust} has an optional parameter`);
      }
      let typed = null;
      let optional = optionalInner(parameter.type);
      const isNullableBool = this.isNullableBool(parameter.type);
      if (isNullableBool) {
        optional = null;
      }
      if (guardType !== null) {
        typed = { type: `enum:${guardType.name}`, rust: guardType.name };
      } else if (optional !== null) {
        typed = this.typeOf(optional, `parameter ${parameter.name.text}`);
      } else {
        typed = this.typeOf(parameter.type, `parameter ${parameter.name.text}`);
      }
      const isWidened = this.floatParamKeys.has(this.floatParamKey(binding, index));
      const isFloatParam = typed.type === 'i32' && (floatParams.has(index) || isWidened);
      if (isFloatParam) {
        typed = { type: 'f64', rust: 'f64' };
      }
      const isOptionalParam = optional !== null && guardType === null;
      if (isOptionalParam) {
        typed = { type: `option:${typed.type}`, rust: `Option<${typed.rust}>` };
      }
      const isPlaceParam = typed.type === 'i32' && isPlaceParameter(node.body, parameter.name.text);
      if (isPlaceParam) {
        typed = { type: 'usize', rust: 'usize' };
      }
      const rust = localName(parameter.name.text);
      const isSessionModule = this.stateTypes !== undefined && this.stateTypes.size > 0;
      const isSessionText = isSessionModule && typed.type === 'str';
      if (isSessionText) {
        scope.set(parameter.name.text, { kind: 'local', rust, type: 'str' });
        params.push({ rust, type: 'str', spelled: '&str' });
        continue;
      }
      const isSessionTexts = isSessionModule && typed.type === 'array:str';
      if (isSessionTexts) {
        scope.set(parameter.name.text, { kind: 'local', rust, type: 'vec:String', isRef: true });
        params.push({ rust, type: 'vec:String', spelled: '&[String]', isBorrowed: true });
        continue;
      }
      const isSessionValue = typed.type.startsWith('state:') || typed.type.startsWith('action:');
      if (isSessionValue) {
        scope.set(parameter.name.text, { kind: 'local', rust, type: typed.type, isRef: true });
        params.push({ rust, type: typed.type, spelled: `&${typed.rust}` });
        continue;
      }
      const isEnumList = typed.type.startsWith('array:enum:');
      if (isEnumList) {
        const entryRust = rustType(typed.type.slice('array:'.length));
        scope.set(parameter.name.text, { kind: 'local', rust, type: typed.type, isRef: true });
        params.push({ rust, type: typed.type, spelled: `&[${entryRust}]` });
        continue;
      }
      const paramBinding = { kind: 'local', rust, type: typed.type };
      const isWhole = typed.type === 'i32' || typed.type === 'option:i32';
      if (isWhole) {
        paramBinding.floatKey = this.floatParamKey(binding, index);
      }
      scope.set(parameter.name.text, paramBinding);
      params.push({ rust, type: typed.type, spelled: typed.rust, isPlace: isPlaceParam });
    }
    const context = { scope, mode: 'function', frame: new Frame(), returns: [], isTop: true, glyph: binding.glyph };
    context.returnStruct = this.declaredReturnStruct(node);
    const stepList = this.scriptStepOf(node.type);
    if (stepList !== null) {
      context.stepList = stepList;
    }
    context.returnStructName = returnStructNameOf(node, binding.rust);
    context.returnStructOrder = node.pos;
    context.returnStructPublic = binding.isExported === true;
    const body = this.block(node.body.statements, context, 1);
    let returnType = null;
    const isGuard = guardType !== null;
    const isGlyph = binding.glyph !== null;
    if (isGuard) {
      returnType = { type: 'bool', rust: 'bool' };
    } else if (isGlyph) {
      returnType = { type: 'str', rust: rustType('str') };
    } else if (binding.returnEnum !== undefined) {
      returnType = this.variantReturnType(binding.returnEnum, context.returns);
    } else {
      returnType = this.returnTypeOf(context.returns, binding.rust, node);
    }
    binding.guard = guardType;
    const fixedBody = this.fixReturns(body, context.returns, returnType);
    const paramText = params.map((param) => `${param.rust}: ${param.spelled}`).join(', ');
    let returnText = '';
    if (returnType.rust !== null) {
      returnText = ` -> ${returnType.rust}`;
    }
    binding.params = params;
    binding.returnType = returnType.type;
    const signature = [returnText, ...params.map((param) => param.spelled)].join(' ');
    this.useSiblingStructs(signature);
    binding.returnsRef = returnType.isRef === true;
    let visibility = '';
    if (binding.isExported) {
      visibility = 'pub ';
    }
    binding.code = `${visibility}fn ${binding.rust}(${paramText})${returnText} {\n${fixedBody.join('\n')}\n}`;
    binding.translated = true;
  }

  guardEnumOf(node, owner) {
    const guard = typeGuardOf(node);
    if (guard === null) {
      return null;
    }
    const enumType = this.declaredEnum(guard.type);
    if (enumType === null) {
      skip(`${owner} guards ${guard.type.getText(this.source)}`);
    }
    return enumType;
  }

  returnTypeOf(returns, owner, node) {
    if (returns.length === 0) {
      return { type: 'unit', rust: null };
    }
    const isDeclared = node.type !== undefined && !isStyleTypeNode(node.type);
    if (isDeclared) {
      const declared = this.typeOf(node.type, `${owner}'s return`);
      const isStruct = declared.type.startsWith('struct:');
      const isAnyBuilt = returns.some((entry) => entry.value.isBuilt === true);
      const isAnyRow = returns.some((entry) => entry.value.isRef === true);
      const isMixed = isAnyBuilt && isAnyRow;
      const isValueStruct = isStruct && this.isStateCopy(declared.type.slice('struct:'.length));
      if (isValueStruct) {
        return { type: declared.type, rust: rustType(declared.type) };
      }
      if (isMixed) {
        skip(`${owner} returns both a row and a struct it builds`);
      }
      const isBuiltStruct = isStruct && isAnyBuilt;
      if (isBuiltStruct) {
        return { type: declared.type, rust: rustType(declared.type) };
      }
      const isEnumList = declared.type.startsWith('array:enum:');
      const ownedList = `vec:${declared.type.slice('array:'.length)}`;
      const isAllOwned = returns.every((entry) => entry.value.type === ownedList);
      if (isEnumList && isAllOwned) {
        return { type: ownedList, rust: rustType(ownedList) };
      }
      return { type: declared.type, rust: declared.rust };
    }
    const types = new Set(returns.map((entry) => entry.value.type));
    const returnsNothing = types.has('undefined');
    if (returnsNothing) {
      return this.optionalReturnType(types, owner);
    }
    if (types.size === 1) {
      const [type] = types;
      const isStruct = type.startsWith('struct:');
      const areBorrowed = returns.every((entry) => entry.value.isRef === true);
      const isBorrowedRow = isStruct && areBorrowed;
      if (isBorrowedRow) {
        return { type, rust: `&'static ${rustType(type)}`, isRef: true };
      }
      return { type, rust: rustType(type) };
    }
    const areTexts = [...types].every(isText);
    if (areTexts) {
      return { type: 'String', rust: 'String' };
    }
    const areNumbers = [...types].every(isNumber);
    if (areNumbers) {
      return { type: 'f64', rust: 'f64' };
    }
    const enumTypes = [...types].filter((type) => type.startsWith('enum:'));
    const areTextsOrEnum = enumTypes.length === 1 && types.has('str') && types.size === 2;
    if (areTextsOrEnum) {
      return { type: 'str', rust: "&'static str" };
    }
    skip(`${owner} returns values of different types`);
  }

  variantReturnType(choice, returns) {
    const { part, prop } = choice;
    this.useEnum(part, prop);
    for (const entry of returns) {
      const text = JSON.parse(entry.value.code);
      entry.value = value(`${prop.enum}::${prop.values[text]}`, `enum:${prop.enum}`);
    }
    return { type: `enum:${prop.enum}`, rust: prop.enum };
  }

  optionalReturnType(types, owner) {
    const others = [...types].filter((type) => type !== 'undefined');
    if (others.length !== 1) {
      skip(`${owner} returns undefined beside values of different types`);
    }
    const [type] = others;
    const isOptional = type.startsWith('option:');
    if (isOptional) {
      return { type, rust: rustType(type) };
    }
    const optional = `option:${type}`;
    return { type: optional, rust: rustType(optional) };
  }

  fixReturns(lines, returns, returnType) {
    let fixed = lines.join('\n');
    for (const entry of returns) {
      const converted = this.convert(entry.value, returnType.type, 'return');
      fixed = fixed.replace(entry.marker, converted);
    }
    return fixed.split('\n');
  }

  variantOfText(type, text, owner) {
    const name = type.slice('enum:'.length);
    const enumType = this.enums.get(name);
    if (enumType === undefined) {
      skip(`${owner} gives '${text}' where ${name} goes`);
    }
    const variant = enumType.variants[text];
    if (variant === undefined) {
      skip(`${owner} gives '${text}', which ${name} lacks`);
    }
    this.useSiblingEnum(name);
    return `${name}::${variant}`;
  }

  convert(item, type, owner) {
    const isOwnedText = type === 'String' || type === 'vec:String' || type.startsWith('option:String');
    const isOwned = type.startsWith('state:') || isOwnedText || isEnumListType(type);
    const isBorrowed = item.isRef === true || item.isPlace === true;
    const isClone = item.type === type && isOwned && isBorrowed;
    if (isClone) {
      return `${this.parenthesised(item, 9)}.clone()`;
    }
    if (item.type === type) {
      return item.code;
    }
    const isOptional = type.startsWith('option:');
    if (isOptional) {
      if (item.type === 'undefined') {
        return 'None';
      }
      const inner = type.slice('option:'.length);
      const converted = this.convert(item, inner, owner);
      return `Some(${converted})`;
    }
    const isEmptyForList = item.isEmptyList === true && isEnumListType(type);
    if (isEmptyForList) {
      return 'Vec::new()';
    }
    const isTextListOwning = item.type === 'array:str' && type === 'vec:String';
    if (isTextListOwning) {
      return `${this.parenthesised(item, 9)}.iter().map(|text| text.to_string()).collect()`;
    }
    const isTextWidening = item.type === 'str' && type === 'String';
    if (isTextWidening) {
      return `${this.parenthesised(item, 9)}.to_string()`;
    }
    const isNumberWidening = item.type === 'i32' && type === 'f64';
    if (isNumberWidening) {
      return `f64::from(${item.code})`;
    }
    const isDelayWidening = item.type === 'u64' && type === 'f64';
    if (isDelayWidening) {
      return `${this.parenthesised(item, 9)} as f64`;
    }
    const isRoundedFloat = item.type === 'f64' && item.isWhole === true;
    const isWholeNumber = isRoundedFloat && type === 'i32';
    if (isWholeNumber) {
      return `${this.parenthesised(item, 9)} as i32`;
    }
    const isUnsigned = type === 'usize' || type === 'u64';
    const isCount = isUnsigned && isWholeLiteral(item);
    if (isCount) {
      return item.code;
    }
    const isLengthAsNumber = item.type === 'usize' && type === 'i32';
    if (isLengthAsNumber) {
      return lengthAsNumber(item).code;
    }
    const isNumberAsDelay = item.type === 'i32' && type === 'u64';
    if (isNumberAsDelay) {
      return `u64::try_from(${item.code}).unwrap_or_default()`;
    }
    const isKnownUnsigned = item.type === 'i32' && type === 'u32' && Number.isInteger(item.number) && item.number >= 0;
    if (isKnownUnsigned) {
      return `u32::try_from(${item.code}).unwrap_or_default()`;
    }
    const isNumberAsCount = item.type === 'i32' && type === 'usize';
    const isFoundPlace = isNumberAsCount && item.isPosition === true;
    if (isFoundPlace) {
      return `usize::try_from(${item.code}).unwrap_or_default()`;
    }
    const isKnownCount = Number.isInteger(item.number) && item.number >= 0;
    const isCountConstant = isNumberAsCount && isKnownCount;
    if (isCountConstant) {
      return `usize::try_from(${item.code}).unwrap_or_default()`;
    }
    const isEnum = type.startsWith('enum:');
    const isVariantText = isEnum && item.type === 'str' && item.literal !== undefined;
    if (isVariantText) {
      return this.variantOfText(type, item.literal, owner);
    }
    const isTextNarrowing = item.type === 'String' && type === 'str';
    if (isTextNarrowing) {
      skip(`${owner} gives a String where a static text goes`);
    }
    const isEnumAsText = item.type.startsWith('enum:') && type === 'str';
    if (isEnumAsText) {
      return this.enumText(item).code;
    }
    skip(`${owner} gives ${item.type} where ${type} goes`);
  }

  parenthesised(item, precedence) {
    if (item.precedence >= precedence) {
      return item.code;
    }
    return `(${item.code})`;
  }

  block(statements, outerContext, depth) {
    const narrowed = new Map(outerContext.narrowed ?? []);
    const context = { ...outerContext, narrowed };
    const lines = [];
    const pad = '    '.repeat(depth);
    const count = statements.length;
    for (let index = 0; index < count; index++) {
      const statement = statements[index];
      const isLast = index === count - 1;
      const produced = this.statement(statement, context, depth, isLast);
      for (const line of produced) {
        lines.push(`${pad}${line}`);
      }
    }
    return lines;
  }

  statement(statement, context, depth, isLast) {
    if (ts.isVariableStatement(statement)) {
      return this.localVariables(statement, context);
    }
    if (ts.isReturnStatement(statement)) {
      const isTail = isLast && context.isTop === true;
      return this.returnStatement(statement, context, isTail);
    }
    if (ts.isIfStatement(statement)) {
      return this.ifStatement(statement, context, depth);
    }
    if (ts.isExpressionStatement(statement)) {
      return this.expressionStatement(statement.expression, context);
    }
    if (ts.isForOfStatement(statement)) {
      return this.forOfStatement(statement, context);
    }
    if (ts.isForStatement(statement)) {
      return this.countedFor(statement, context);
    }
    if (ts.isSwitchStatement(statement)) {
      const isTail = isLast && context.isTop === true;
      return this.actionSwitch(statement, context, isTail);
    }
    skip(`statement ${kindName(statement)}`);
  }

  localVariables(statement, context) {
    const isConst = (statement.declarationList.flags & ts.NodeFlags.Const) !== 0;
    if (!isConst) {
      return this.mutableVariables(statement, context);
    }
    const lines = [];
    for (const declaration of statement.declarationList.declarations) {
      const isListPattern = ts.isArrayBindingPattern(declaration.name);
      if (isListPattern) {
        const patternLines = this.textListPattern(declaration, context);
        lines.push(...patternLines);
        continue;
      }
      const isFieldPattern = ts.isObjectBindingPattern(declaration.name) && declaration.initializer !== undefined;
      if (isFieldPattern) {
        this.constantFields(declaration.name, declaration.initializer, context);
        continue;
      }
      if (!ts.isIdentifier(declaration.name)) {
        skip('local constant with a pattern');
      }
      const name = declaration.name.text;
      const isFilledList = context.mode === 'function' && isEmptyTypedList(declaration);
      if (isFilledList) {
        lines.push(this.filledList(declaration, context));
        continue;
      }
      const timer = this.timerStart(declaration.initializer, context);
      if (timer !== null) {
        const rust = localName(name);
        context.scope.set(name, { kind: 'timer', rust });
        lines.push(`let ${rust} = ${timer[0]}`, ...timer.slice(1));
        continue;
      }
      const item = this.expression(declaration.initializer, context);
      const rust = localName(name);
      const binding = { kind: 'local', rust, type: item.type, isRef: item.isRef === true };
      binding.isWhole = item.isWhole === true;
      binding.isPosition = item.isPosition === true;
      context.scope.set(name, binding);
      lines.push(`let ${rust} = ${item.code};`);
    }
    return lines;
  }

  filledList(declaration, context) {
    const name = declaration.name.text;
    const floatKey = `${this.fileKey}:let@${declaration.pos}`;
    let entry = this.typeOf(declaration.type.elementType, `list ${name}`);
    const isWidened = entry.type === 'i32' && this.floatParamKeys.has(floatKey);
    if (isWidened) {
      entry = { type: 'f64', rust: 'f64' };
    }
    const rust = localName(name);
    context.scope.set(name, { kind: 'local', rust, type: `vec:${entry.type}`, isFilled: true, floatKey });
    return `let mut ${rust}: Vec<${entry.rust}> = Vec::new();`;
  }

  listPush(call, context) {
    const callee = call.expression;
    const isMethod = ts.isPropertyAccessExpression(callee) && ts.isIdentifier(callee.expression);
    if (!isMethod) {
      return null;
    }
    const isPush = callee.name.text === 'push';
    const binding = context.scope.get(callee.expression.text);
    const isFilled = binding !== undefined && binding.isFilled === true;
    const isListPush = isPush && isFilled;
    if (!isListPush) {
      return null;
    }
    if (call.arguments.length !== 1) {
      skip('push of several entries');
    }
    const item = this.expression(call.arguments[0], context);
    const entryType = binding.type.slice('vec:'.length);
    this.widenWholeLocal(binding, entryType, item);
    const code = this.convert(item, entryType, `an entry of ${callee.expression.text}`);
    return [`${binding.rust}.push(${code});`];
  }

  widenWholeLocal(binding, type, item) {
    const isWholeSlot = type === 'i32' && binding.floatKey !== undefined;
    const isFloatItem = item.type === 'f64';
    const isWidening = isWholeSlot && isFloatItem;
    if (isWidening) {
      this.widen(binding.floatKey);
    }
  }

  countedFor(statement, context) {
    const list = statement.initializer;
    const isLetList = list !== undefined && ts.isVariableDeclarationList(list) && (list.flags & ts.NodeFlags.Let) !== 0;
    if (!isLetList) {
      skip('for without a let counter');
    }
    const hasParts = statement.condition !== undefined && statement.incrementor !== undefined;
    if (!hasParts) {
      skip('for without a condition or a step');
    }
    if (hasContinue(statement.statement)) {
      skip('for with a continue');
    }
    const scope = new Scope(context.scope);
    const loopContext = { ...context, scope, isTop: false };
    const lines = this.mutableVariables({ declarationList: list }, loopContext);
    const condition = this.expression(statement.condition, loopContext);
    if (condition.type !== 'bool') {
      skip(`for while a ${condition.type}`);
    }
    const bodyStatements = this.statementsOf(statement.statement);
    const body = this.block(bodyStatements, loopContext, 1);
    const step = this.expressionStatement(statement.incrementor, loopContext);
    lines.push(`while ${condition.code} {`);
    lines.push(...body);
    for (const line of step) {
      lines.push(`    ${line}`);
    }
    lines.push('}');
    return lines;
  }

  textListPattern(declaration, context) {
    const split = this.splitPattern(declaration, context);
    if (split !== null) {
      return split;
    }
    const item = this.expression(declaration.initializer, context);
    const isTextList = item.type === 'vec:String';
    if (!isTextList) {
      skip(`local list pattern on a ${item.type}`);
    }
    const lines = [];
    for (const [index, element] of declaration.name.elements.entries()) {
      if (ts.isOmittedExpression(element)) {
        continue;
      }
      const isPlain = ts.isIdentifier(element.name) && element.dotDotDotToken === undefined && element.initializer === undefined;
      if (!isPlain) {
        skip('local list pattern with a rest, a default or a nested pattern');
      }
      const name = element.name.text;
      const rust = localName(name);
      context.scope.set(name, { kind: 'local', rust, type: 'String' });
      let entry = `get(${index})`;
      if (index === 0) {
        entry = 'first()';
      }
      const code = `${this.parenthesised(item, 9)}.${entry}.cloned().unwrap_or_default()`;
      lines.push(`let ${rust} = ${code};`);
    }
    return lines;
  }

  splitPattern(declaration, context) {
    const initializer = unwrap(declaration.initializer);
    const isCall = ts.isCallExpression(initializer) && ts.isPropertyAccessExpression(initializer.expression);
    if (!isCall) {
      return null;
    }
    const isSplit = initializer.expression.name.text === 'split';
    const [separator] = initializer.arguments;
    const hasTextSeparator = initializer.arguments.length === 1 && ts.isStringLiteral(separator);
    if (!isSplit || !hasTextSeparator) {
      return null;
    }
    const text = this.expression(initializer.expression.expression, context);
    const isText = text.type === 'str' || text.type === 'String';
    if (!isText) {
      return null;
    }
    const pattern = splitSeparator(separator.text);
    const lines = [];
    for (const [index, element] of declaration.name.elements.entries()) {
      if (ts.isOmittedExpression(element)) {
        continue;
      }
      const isPlain = ts.isIdentifier(element.name) && element.dotDotDotToken === undefined && element.initializer === undefined;
      if (!isPlain) {
        skip('local list pattern with a rest, a default or a nested pattern');
      }
      const name = element.name.text;
      const rust = localName(name);
      context.scope.set(name, { kind: 'local', rust, type: 'str' });
      let entry = `nth(${index})`;
      if (index === 0) {
        entry = 'next()';
      }
      const code = `${this.parenthesised(text, 9)}.split(${pattern}).${entry}.unwrap_or_default()`;
      lines.push(`let ${rust} = ${code};`);
    }
    return lines;
  }

  mutableVariables(statement, context) {
    const isFunction = context.mode === 'function';
    if (!isFunction) {
      skip('let variable outside a helper function');
    }
    const lines = [];
    for (const declaration of statement.declarationList.declarations) {
      const isPlain = ts.isIdentifier(declaration.name) && declaration.initializer !== undefined;
      if (!isPlain) {
        skip('let variable without a name and a value');
      }
      const name = declaration.name.text;
      const floatKey = `${this.fileKey}:let@${declaration.pos}`;
      let item = this.expression(declaration.initializer, context);
      const isWidened = item.type === 'i32' && this.floatParamKeys.has(floatKey);
      if (isWidened) {
        item = this.floatLiteral(item);
      }
      const isNumeric = isNumber(item.type);
      const isEnumList = isEnumListType(item.type);
      if (!isNumeric && !isEnumList) {
        skip(`let variable ${name} of a ${item.type}`);
      }
      const rust = localName(name);
      context.scope.set(name, { kind: 'local', rust, type: item.type, isMutable: true, floatKey });
      lines.push(`let mut ${rust} = ${item.code};`);
    }
    return lines;
  }

  forOfStatement(statement, context) {
    const list = statement.initializer;
    const isConstDeclaration = ts.isVariableDeclarationList(list) && (list.flags & ts.NodeFlags.Const) !== 0;
    if (!isConstDeclaration) {
      skip('for-of without one const row');
    }
    const [declaration] = list.declarations;
    const hasOneName = list.declarations.length === 1 && ts.isIdentifier(declaration.name);
    if (!hasOneName) {
      skip('for-of without one const row');
    }
    const source = this.expression(statement.expression, context);
    const isRows = source.type.startsWith('array:struct:');
    if (!isRows) {
      skip(`for-of over a ${source.type}`);
    }
    const struct = source.type.slice('array:struct:'.length);
    const name = declaration.name.text;
    const rust = localName(name);
    const scope = new Scope(context.scope);
    scope.set(name, { kind: 'item', rust, struct });
    const bodyStatements = this.statementsOf(statement.statement);
    const inner = this.block(bodyStatements, { ...context, scope, isTop: false }, 1);
    const lines = [`for ${rust} in ${this.parenthesised(source, 9)}.iter() {`];
    lines.push(...inner);
    lines.push('}');
    return lines;
  }

  returnStatement(statement, context, isTail) {
    const isEffectBody = context.isEffectBody === true;
    if (isEffectBody) {
      return this.effectReturn(statement, context);
    }
    const isBare = statement.expression === undefined;
    const isHandler = context.mode === 'handler';
    const isHandlerExit = isBare && isHandler && context.returns === undefined;
    if (isHandlerExit) {
      return ['return;'];
    }
    if (isBare) {
      skip('return without a value');
    }
    let item = null;
    const isUndefined = ts.isIdentifier(statement.expression) && statement.expression.text === 'undefined';
    const glyphKey = glyphKeyOf(statement.expression, context.glyph);
    if (glyphKey !== null) {
      item = value(rustString(glyphKey), 'str');
    } else if (isUndefined) {
      item = value('None', 'undefined');
    } else {
      item = this.returnedValue(statement.expression, context);
    }
    if (context.returns === undefined) {
      skip('return inside a handler');
    }
    const marker = `\u0000return${context.returns.length}\u0000`;
    context.returns.push({ value: item, marker });
    if (isTail) {
      return [marker];
    }
    return [`return ${marker};`];
  }

  returnedValue(expression, context) {
    const isFunction = context.mode === 'function';
    const isObject = ts.isObjectLiteralExpression(unwrap(expression));
    const isReturnedObject = isFunction && isObject;
    const stateObject = this.stateObjectOf(unwrap(expression), null, context);
    if (stateObject !== null) {
      return stateObject;
    }
    const isStepList = context.stepList !== undefined;
    if (isStepList) {
      const steps = this.stepsOf(unwrap(expression), context.stepList, context);
      if (steps !== null) {
        return steps;
      }
    }
    const isPresenceReturn = isReturnedObject && isPresenceObject(unwrap(expression));
    if (isPresenceReturn) {
      return value(this.presenceCode(unwrap(expression), 'presence'), 'PresenceMotion');
    }
    if (isReturnedObject) {
      const built = this.returnedObject(unwrap(expression), context);
      if (built !== null) {
        return built;
      }
    }
    return this.expression(expression, context);
  }

  declaredReturnStruct(node) {
    const declared = node.type;
    if (declared === undefined) {
      return null;
    }
    const isNamed = ts.isTypeReferenceNode(declared) && ts.isIdentifier(declared.typeName);
    if (!isNamed) {
      return null;
    }
    let typed = null;
    try {
      typed = this.typeOf(declared, 'the return');
    } catch (error) {
      if (!(error instanceof Skip)) {
        throw error;
      }
      return null;
    }
    if (!typed.type.startsWith('struct:')) {
      return null;
    }
    return typed.type.slice('struct:'.length);
  }

  returnedObject(node, context) {
    const entries = [];
    for (const property of node.properties) {
      const isShorthand = ts.isShorthandPropertyAssignment(property);
      const isAssignment = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      const isKnownShape = isShorthand || isAssignment;
      if (!isKnownShape) {
        return null;
      }
      let written = property.name;
      if (isAssignment) {
        written = property.initializer;
      }
      const item = this.expression(written, context);
      entries.push({ key: property.name.text, item });
    }
    let structName = context.returnStruct;
    if (structName === null) {
      structName = this.ownReturnStruct(entries, context);
    }
    if (structName === null) {
      return null;
    }
    const fieldTypes = this.structs.get(structName);
    const byKey = new Map(entries.map((entry) => [entry.key, entry.item]));
    const fields = [];
    const reads = [];
    for (const [key, field] of fieldTypes) {
      const item = byKey.get(key);
      if (item === undefined) {
        return null;
      }
      reads.push(...item.reads);
      const code = this.convert(item, field.type, `the returned ${structName}.${key}`);
      const isSameName = code === field.rust;
      if (isSameName) {
        fields.push(code);
        continue;
      }
      fields.push(`${field.rust}: ${code}`);
    }
    const isLeftOver = byKey.size !== fieldTypes.size;
    if (isLeftOver) {
      return null;
    }
    const code = `${structName} { ${fields.join(', ')} }`;
    const built = value(code, `struct:${structName}`, 9, [...new Set(reads)]);
    built.isBuilt = true;
    return built;
  }

  ownReturnStruct(entries, context) {
    const name = context.returnStructName;
    const known = this.structs.get(name);
    if (known !== undefined) {
      return name;
    }
    const fieldTypes = new Map();
    for (const entry of entries) {
      const type = entry.item.type;
      const isCopied = isNumber(type) || type === 'bool';
      if (!isCopied) {
        return null;
      }
      fieldTypes.set(entry.key, { rust: localName(entry.key), type });
    }
    this.defineStruct(name, fieldTypes, context.returnStructPublic, context.returnStructOrder);
    this.copiedStructs.add(name);
    return name;
  }

  ifStatement(statement, context, depth) {
    const optionLines = this.optionIf(statement, context);
    if (optionLines !== null) {
      return optionLines;
    }
    const thenScope = new Scope(context.scope);
    const narrowing = this.guardNarrowing(statement.expression, context);
    let condition = null;
    if (narrowing === null) {
      condition = this.expression(statement.expression, context);
    } else {
      condition = value(narrowing.code, 'bool');
      thenScope.set(narrowing.name, narrowing.binding);
    }
    if (condition.type !== 'bool') {
      skip(`if on a ${condition.type}`);
    }
    const thenStatements = this.statementsOf(statement.thenStatement);
    const lines = [`if ${condition.code} {`];
    const inner = this.block(thenStatements, { ...context, scope: thenScope, isTop: false }, 1);
    if (statement.elseStatement === undefined) {
      const collapsed = collapsedIf(condition.code, inner);
      if (collapsed !== null) {
        return collapsed;
      }
    }
    lines.push(...inner);
    if (statement.elseStatement === undefined) {
      lines.push('}');
      return lines;
    }
    const elseStatements = this.statementsOf(statement.elseStatement);
    lines.push('} else {');
    const elseLines = this.block(elseStatements, { ...context, scope: new Scope(context.scope), isTop: false }, 1);
    lines.push(...elseLines);
    lines.push('}');
    return lines;
  }

  optionIf(statement, context) {
    const test = this.optionTest(statement.expression, context);
    if (test === null) {
      return null;
    }
    const { subject, isPresent, node } = test;
    const followsState = subject.reads.length > 0;
    if (followsState) {
      skip('if on an optional value that follows state');
    }
    let base = node.getText(this.source);
    if (ts.isPropertyAccessExpression(node)) {
      base = node.name.text;
    }
    const local = localName(base);
    const innerType = subject.type.slice('option:'.length);
    const binding = { kind: 'local', rust: local, type: innerType };
    binding.isRef = subject.isRef === true;
    binding.floatKey = subject.floatKey;
    const isRow = innerType.startsWith('struct:');
    const needsBorrow = isRow && !binding.isRef;
    let subjectCode = subject.code;
    if (needsBorrow) {
      subjectCode = `&${this.parenthesised(subject, 9)}`;
      binding.isRef = true;
    }
    const text = node.getText(this.source);
    const hasElse = statement.elseStatement !== undefined;
    const thenStatements = this.statementsOf(statement.thenStatement);
    const head = `Some(${local}) = ${subjectCode}`;
    if (isPresent) {
      const thenContext = this.narrowedContext(context, node, text, binding);
      const lines = [`if let ${head} {`];
      lines.push(...this.block(thenStatements, thenContext, 1));
      if (!hasElse) {
        lines.push('}');
        return lines;
      }
      const elseStatements = this.statementsOf(statement.elseStatement);
      const elseContext = { ...context, scope: new Scope(context.scope), isTop: false };
      lines.push('} else {');
      lines.push(...this.block(elseStatements, elseContext, 1));
      lines.push('}');
      return lines;
    }
    const lastStatement = thenStatements[thenStatements.length - 1];
    const endsInReturn = lastStatement !== undefined && ts.isReturnStatement(lastStatement);
    const isGuard = endsInReturn && !hasElse;
    if (!isGuard) {
      skip('if on a missing optional value that does not return');
    }
    const elseContext = { ...context, scope: new Scope(context.scope), isTop: false };
    const lines = [`let ${head} else {`];
    lines.push(...this.block(thenStatements, elseContext, 1));
    lines.push('};');
    if (ts.isIdentifier(node)) {
      context.scope.set(node.text, binding);
    } else {
      context.narrowed.set(text, binding);
    }
    return lines;
  }

  narrowedContext(context, node, text, binding) {
    const scope = new Scope(context.scope);
    const narrowed = new Map(context.narrowed ?? []);
    if (ts.isIdentifier(node)) {
      scope.set(node.text, binding);
    } else {
      narrowed.set(text, binding);
    }
    return { ...context, scope, narrowed, isTop: false };
  }

  optionTest(expression, context) {
    const inner = unwrap(expression);
    const isNegation = ts.isPrefixUnaryExpression(inner) && inner.operator === K.ExclamationToken;
    if (isNegation) {
      const negated = this.optionTest(inner.operand, context);
      const isTruthTest = negated !== null && negated.isTruth === true;
      if (!isTruthTest) {
        return null;
      }
      return { ...negated, isPresent: false, isTruth: false };
    }
    const absence = absenceTestOf(inner);
    if (absence !== null) {
      const isReadable = isReadableNode(absence.node);
      if (!isReadable) {
        return null;
      }
      const subject = this.expression(absence.node, context);
      const isOptional = subject.type.startsWith('option:');
      if (!isOptional) {
        return null;
      }
      return { subject, isPresent: absence.isPresent, node: absence.node };
    }
    const isReadable = isReadableNode(inner);
    if (!isReadable) {
      return null;
    }
    const subject = this.expression(inner, context);
    const isOptional = subject.type.startsWith('option:');
    if (!isOptional) {
      return null;
    }
    const innerType = subject.type.slice('option:'.length);
    const isAlwaysTruthy = innerType.startsWith('struct:') || innerType.startsWith('enum:');
    if (!isAlwaysTruthy) {
      return null;
    }
    return { subject, isPresent: true, node: inner, isTruth: true };
  }

  guardNarrowing(expression, context) {
    const inner = unwrap(expression);
    const isCall = ts.isCallExpression(inner) && ts.isIdentifier(inner.expression);
    const hasOneArgument = isCall && inner.arguments.length === 1;
    if (!hasOneArgument) {
      return null;
    }
    const binding = context.scope.get(inner.expression.text);
    const isFunction = binding !== undefined && binding.kind === 'fn';
    if (!isFunction) {
      return null;
    }
    const isGuardNode = binding.node !== undefined && typeGuardOf(binding.node) !== null;
    if (!isGuardNode) {
      return null;
    }
    const [argument] = inner.arguments;
    if (!ts.isIdentifier(argument)) {
      skip(`${binding.rust} on something else than a name`);
    }
    const subject = this.expression(argument, context);
    if (!isText(subject.type)) {
      skip(`${binding.rust} on a ${subject.type}`);
    }
    this.translateFunction(binding);
    const isImported = binding.module !== undefined;
    if (isImported) {
      this.useItem(binding.row.path, binding.rust);
    }
    const enumName = binding.guard.name;
    const fromText = this.enumFromTextHelper(enumName);
    let textCode = subject.code;
    if (subject.type === 'String') {
      textCode = `&${this.parenthesised(subject, 9)}`;
    }
    const rust = localName(argument.text);
    const code = `let Some(${rust}) = ${fromText}(${textCode}) && ${binding.rust}(${rust})`;
    const narrowed = { kind: 'local', rust, type: `enum:${enumName}` };
    return { code, name: argument.text, binding: narrowed };
  }

  enumFromTextHelper(enumName) {
    const enumType = this.enumTypeOf(enumName);
    if (enumType === null) {
      skip(`a ${enumName} from a text, which the module does not name`);
    }
    const helperName = `${snake(enumName)}_from_text`;
    const arms = [];
    for (const [text, variant] of Object.entries(enumType.variants)) {
      arms.push(`        ${rustString(text)} => Some(${enumName}::${variant}),`);
    }
    const code = [
      `fn ${helperName}(text: &str) -> Option<${enumName}> {`,
      '    match text {',
      ...arms,
      '        _ => None,',
      '    }',
      '}',
    ].join('\n');
    this.addHelper(helperName, code);
    return helperName;
  }

  statementsOf(node) {
    if (ts.isBlock(node)) {
      return node.statements;
    }
    return [node];
  }

  expressionStatement(node, context) {
    const inner = unwrap(node);
    const isCompound = ts.isBinaryExpression(inner) && COMPOUND_ASSIGNMENTS[inner.operatorToken.kind] !== undefined;
    if (isCompound) {
      return this.compoundAssignment(inner, context);
    }
    const isAssignment = ts.isBinaryExpression(inner) && inner.operatorToken.kind === K.EqualsToken;
    if (isAssignment) {
      return this.letAssignment(inner, context);
    }
    if (!ts.isCallExpression(inner)) {
      skip(`expression statement ${kindName(inner)}`);
    }
    const callee = inner.expression;
    if (ts.isIdentifier(callee)) {
      const binding = context.scope.get(callee.text);
      const isSetter = binding !== undefined && binding.kind === 'setter';
      if (isSetter) {
        return this.setterCall(binding.state, inner.arguments, context);
      }
    }
    const cleared = this.timerClear(inner, context);
    if (cleared !== null) {
      return [cleared];
    }
    const pushed = this.listPush(inner, context);
    if (pushed !== null) {
      return pushed;
    }
    const delayed = this.delayedHandlerCall(inner, context);
    if (delayed !== null) {
      return [delayed];
    }
    const focused = this.focusCall(inner, context);
    if (focused !== null) {
      return focused;
    }
    const scrolled = this.windowScrollCall(inner, context);
    if (scrolled !== null) {
      return scrolled;
    }
    const item = this.expression(inner, context);
    return [`${item.code};`];
  }

  windowScrollCall(call, context) {
    const options = windowScrollOptions(call);
    if (options === null) {
      return null;
    }
    if (context.mode !== 'handler') {
      skip('window.scrollTo outside a handler');
    }
    let top = null;
    let behavior = null;
    for (const property of options.properties) {
      const isShorthand = ts.isShorthandPropertyAssignment(property);
      const isAssignment = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      const isKnownShape = isShorthand || isAssignment;
      if (!isKnownShape) {
        skip('window.scrollTo with an option of another shape');
      }
      const key = property.name.text;
      let written = property.name;
      if (isAssignment) {
        written = property.initializer;
      }
      const writtenInner = unwrap(written);
      const isNumber = ts.isNumericLiteral(writtenInner);
      const isWholeNumber = isNumber && Number.isInteger(Number(writtenInner.text));
      const isTop = key === 'top';
      const isWholeTop = isTop && isWholeNumber;
      if (isWholeTop) {
        const whole = Number(writtenInner.text);
        top = `${whole}.0`;
        continue;
      }
      const item = this.expression(written, context);
      if (isTop) {
        top = this.convert(item, 'f64', 'window.scrollTo top');
        continue;
      }
      if (key === 'behavior') {
        if (!isText(item.type)) {
          skip(`window.scrollTo behavior set to a ${item.type}`);
        }
        behavior = item.code;
        continue;
      }
      skip(`window.scrollTo with the option ${key}`);
    }
    const isComplete = top !== null && behavior !== null;
    if (!isComplete) {
      skip('window.scrollTo without top and behavior');
    }
    this.useCrate('window_scroll::scroll_window_to');
    return [`scroll_window_to(${top}, ${behavior});`];
  }

  letAssignment(node, context) {
    const target = unwrap(node.left);
    if (!ts.isIdentifier(target)) {
      skip('assignment to something else than a name');
    }
    const binding = context.scope.get(target.text);
    const isMutable = binding !== undefined && binding.isMutable === true;
    if (!isMutable) {
      skip('assignment to something else than a let variable');
    }
    const item = this.expression(node.right, context);
    this.widenWholeLocal(binding, binding.type, item);
    const code = this.convert(item, binding.type, target.text);
    return [`${binding.rust} = ${code};`];
  }

  compoundAssignment(node, context) {
    const target = unwrap(node.left);
    if (!ts.isIdentifier(target)) {
      skip('compound assignment to a non-name');
    }
    const binding = context.scope.get(target.text);
    const isMutable = binding !== undefined && binding.isMutable === true;
    if (!isMutable) {
      skip(`compound assignment to ${target.text}, which is not a let variable`);
    }
    const operator = COMPOUND_ASSIGNMENTS[node.operatorToken.kind];
    const item = this.expression(node.right, context);
    this.widenWholeLocal(binding, binding.type, item);
    const code = this.convert(item, binding.type, target.text);
    return [`${binding.rust} ${operator} ${code};`];
  }

  setterCall(state, args, context) {
    if (context.mode !== 'handler') {
      skip('state set outside a handler');
    }
    if (args.length !== 1) {
      skip('setter with several arguments');
    }
    state.isSet = true;
    if (state.isCaptured === true) {
      state.used = true;
    }
    const [argument] = args;
    const inner = unwrap(argument);
    const isUpdater = ts.isArrowFunction(inner) || ts.isFunctionExpression(inner);
    if (isUpdater) {
      return this.updaterCall(state, inner, context);
    }
    const updaterFunction = this.updaterFunctionOf(inner, context);
    if (updaterFunction !== null) {
      return this.functionUpdaterCall(state, updaterFunction);
    }
    const item = this.expression(argument, context);
    let code = this.convert(item, state.type, `${state.rust}'s new value`);
    const isLocalText = item.type === 'String' && /^[a-z_][a-z0-9_]*$/.test(item.code);
    if (isLocalText) {
      code = `${item.code}.clone()`;
    }
    return [`${state.rust}.set(${code});`];
  }

  updaterCall(state, updater, context) {
    const [parameter] = updater.parameters;
    const hasOneName = updater.parameters.length === 1 && ts.isIdentifier(parameter.name);
    if (!hasOneName) {
      skip('updater with another shape');
    }
    if (!ts.isExpression(updater.body)) {
      return this.blockUpdaterCall(state, updater, context);
    }
    const body = unwrap(updater.body);
    const isToggle =
      ts.isPrefixUnaryExpression(body) &&
      body.operator === K.ExclamationToken &&
      ts.isIdentifier(unwrap(body.operand)) &&
      unwrap(body.operand).text === parameter.name.text;
    if (isToggle) {
      if (this.isLeptos) {
        return [`${state.rust}.update(|current| *current = !*current);`];
      }
      return [`${state.rust}.toggle();`];
    }
    const scope = new Scope(context.scope);
    scope.set(parameter.name.text, { kind: 'local', rust: '*current', type: state.type, isDeref: true });
    const step = this.updaterStep(body, parameter.name.text);
    const isNumberStep = step !== null && isNumber(state.type);
    if (isNumberStep) {
      const amount = this.expression(step.amount, { ...context, scope });
      const signedStep = this.signedCountStep(state, step, amount);
      if (signedStep !== null) {
        return signedStep;
      }
      const amountCode = this.convert(amount, state.type, `${state.rust}'s update`);
      const assignment = `*current ${step.operator} ${amountCode}`;
      if (this.isLeptos) {
        return [`${state.rust}.update(|current| ${assignment});`];
      }
      return [`${state.rust}.with_mut(|current| ${assignment});`];
    }
    const item = this.expression(updater.body, { ...context, scope });
    const code = this.convert(item, state.type, `${state.rust}'s update`);
    if (this.isLeptos) {
      return [`${state.rust}.update(|current| *current = ${code});`];
    }
    return [`${state.rust}.with_mut(|current| *current = ${code});`];
  }

  updaterFunctionOf(node, context) {
    if (!ts.isIdentifier(node)) {
      return null;
    }
    const binding = context.scope.get(node.text);
    const isFunction = binding !== undefined && binding.kind === 'fn';
    if (!isFunction) {
      return null;
    }
    return binding;
  }

  functionUpdaterCall(state, binding) {
    this.translateFunction(binding);
    const takesOne = binding.params.length === 1;
    if (!takesOne) {
      skip(`updater ${binding.rust} takes ${binding.params.length} values`);
    }
    const [param] = binding.params;
    const fits = param.type === state.type && binding.returnType === state.type;
    if (!fits) {
      skip(`updater ${binding.rust} does not map a ${state.type} to a ${state.type}`);
    }
    binding.used = true;
    if (this.isLeptos) {
      return [`${state.rust}.update(|current| *current = ${binding.rust}(*current));`];
    }
    return [`${state.rust}.with_mut(|current| *current = ${binding.rust}(*current));`];
  }

  blockUpdaterCall(state, updater, context) {
    const [parameter] = updater.parameters;
    const statements = updater.body.statements;
    const lastIndex = statements.length - 1;
    const last = statements[lastIndex];
    const returnsValue = last !== undefined && ts.isReturnStatement(last) && last.expression !== undefined;
    if (!returnsValue) {
      skip('updater block without a final return');
    }
    const scope = new Scope(context.scope);
    scope.set(parameter.name.text, { kind: 'local', rust: '*current', type: state.type, isDeref: true });
    const updaterContext = { ...context, scope, isTop: false };
    const lines = [];
    for (const statement of statements.slice(0, lastIndex)) {
      const early = this.earlyUpdaterReturn(state, statement, updaterContext);
      if (early !== null) {
        lines.push(...early);
        continue;
      }
      const isConstant = ts.isVariableStatement(statement);
      if (!isConstant) {
        skip(`updater block with a ${kindName(statement)}`);
      }
      lines.push(...this.localVariables(statement, updaterContext));
    }
    const item = this.expression(last.expression, updaterContext);
    const code = this.convert(item, state.type, `${state.rust}'s update`);
    lines.push(`*current = ${code};`);
    let method = 'with_mut';
    if (this.isLeptos) {
      method = 'update';
    }
    const body = lines.map((line) => `    ${line}`);
    return [`${state.rust}.${method}(|current| {`, ...body, '});'];
  }

  earlyUpdaterReturn(state, statement, context) {
    const isPlainIf = ts.isIfStatement(statement) && statement.elseStatement === undefined;
    if (!isPlainIf) {
      return null;
    }
    let returned = statement.thenStatement;
    const isOneStatementBlock = ts.isBlock(returned) && returned.statements.length === 1;
    if (isOneStatementBlock) {
      [returned] = returned.statements;
    }
    const isValueReturn = ts.isReturnStatement(returned) && returned.expression !== undefined;
    if (!isValueReturn) {
      return null;
    }
    const test = this.expression(statement.expression, context);
    if (test.type !== 'bool') {
      skip(`updater block tests a ${test.type}`);
    }
    const item = this.expression(returned.expression, context);
    const code = this.convert(item, state.type, `${state.rust}'s update`);
    return [`if ${test.code} {`, `    *current = ${code};`, '    return;', '}'];
  }

  signedCountStep(state, step, amount) {
    const isCountState = state.type === 'usize';
    const isSignedName = amount.type === 'i32' && /^[a-z_][a-z0-9_]*$/.test(amount.code);
    const isAdd = step.operator === '+=';
    const isSignedAdd = isCountState && isSignedName && isAdd;
    if (!isSignedAdd) {
      return null;
    }
    const offset = `${amount.code}_offset`;
    const offsetLine = `let ${offset} = isize::try_from(${amount.code}).unwrap_or_default();`;
    const assignment = `*current = current.saturating_add_signed(${offset})`;
    if (this.isLeptos) {
      return [offsetLine, `${state.rust}.update(|current| ${assignment});`];
    }
    return [offsetLine, `${state.rust}.with_mut(|current| ${assignment});`];
  }

  updaterStep(body, parameterName) {
    const isBinary = ts.isBinaryExpression(body);
    if (!isBinary) {
      return null;
    }
    const left = unwrap(body.left);
    const readsCurrent = ts.isIdentifier(left) && left.text === parameterName;
    if (!readsCurrent) {
      return null;
    }
    const operatorKind = body.operatorToken.kind;
    if (operatorKind === K.PlusToken) {
      return { operator: '+=', amount: body.right };
    }
    if (operatorKind === K.MinusToken) {
      return { operator: '-=', amount: body.right };
    }
    return null;
  }

  expression(node, context) {
    const inner = unwrap(node);
    const narrowed = this.narrowedBinding(inner, context);
    if (narrowed !== undefined) {
      return this.read(narrowed, context, narrowed.rust);
    }
    if (ts.isStringLiteral(inner) || ts.isNoSubstitutionTemplateLiteral(inner)) {
      const text = value(rustString(inner.text), 'str');
      text.literal = inner.text;
      return text;
    }
    const number = this.numberLiteral(inner);
    if (number !== null) {
      const isNegative = number.code.startsWith('-');
      let precedence = 9;
      if (isNegative) {
        precedence = 8;
      }
      return value(number.code, number.type, precedence);
    }
    if (inner.kind === K.TrueKeyword) {
      return value('true', 'bool');
    }
    if (inner.kind === K.FalseKeyword) {
      return value('false', 'bool');
    }
    if (inner.kind === K.NullKeyword) {
      return value('None', 'undefined');
    }
    if (ts.isIdentifier(inner)) {
      return this.identifier(inner.text, context);
    }
    if (ts.isPrefixUnaryExpression(inner)) {
      return this.prefix(inner, context);
    }
    if (ts.isBinaryExpression(inner)) {
      return this.binary(inner, context);
    }
    if (ts.isTemplateExpression(inner)) {
      return this.template(inner, context);
    }
    if (ts.isCallExpression(inner)) {
      return this.call(inner, context);
    }
    if (ts.isPropertyAccessExpression(inner)) {
      return this.property(inner, context);
    }
    if (ts.isObjectLiteralExpression(inner)) {
      const stateObject = this.stateObjectOf(inner, null, context);
      if (stateObject !== null) {
        return stateObject;
      }
      const isPresence = isPresenceObject(inner);
      if (isPresence) {
        return value(this.presenceCode(inner, 'presence'), 'PresenceMotion');
      }
      return this.styleObject(inner, context);
    }
    if (ts.isElementAccessExpression(inner)) {
      return this.elementAccess(inner, context);
    }
    if (ts.isArrayLiteralExpression(inner)) {
      const list = this.textListValue(inner, context);
      if (list !== null) {
        return list;
      }
      const enumList = this.enumListValue(inner, context);
      if (enumList !== null) {
        return enumList;
      }
    }
    if (ts.isConditionalExpression(inner)) {
      return this.choice(inner, context);
    }
    skip(`expression ${kindName(inner)}`);
  }

  choice(node, context) {
    const test = this.expression(node.condition, context);
    if (test.type !== 'bool') {
      skip(`choice on a ${test.type}`);
    }
    const picked = this.choiceSide(node.whenTrue, context);
    const otherwise = this.choiceSide(node.whenFalse, context);
    let type = picked.type;
    const isPickedMissing = picked.type === 'undefined';
    if (isPickedMissing) {
      type = otherwise.type;
    }
    const isMissing = isPickedMissing || otherwise.type === 'undefined';
    if (isMissing) {
      const isAlreadyOptional = type.startsWith('option:');
      if (!isAlreadyOptional) {
        type = `option:${type}`;
      }
    }
    const pickedCode = this.convert(picked, type, 'a choice');
    const otherwiseCode = this.convert(otherwise, type, 'a choice');
    const reads = [...new Set([...test.reads, ...picked.reads, ...otherwise.reads])];
    const code = `if ${test.code} { ${pickedCode} } else { ${otherwiseCode} }`;
    return value(code, type, 0, reads);
  }

  enumListValue(node, context) {
    let entryType = null;
    const parts = [];
    const reads = [];
    let plain = [];
    const closePlain = () => {
      if (plain.length > 0) {
        parts.push(`vec![${plain.join(', ')}]`);
      }
      plain = [];
    };
    for (const element of node.elements) {
      const isSpread = ts.isSpreadElement(element);
      let item = null;
      let type = null;
      if (isSpread) {
        item = this.expression(element.expression, context);
        type = listEntryType(item.type);
      } else {
        item = this.expression(element, context);
        type = item.type;
      }
      const isEnum = type !== null && type.startsWith('enum:');
      if (!isEnum) {
        return null;
      }
      const isOtherEnum = entryType !== null && entryType !== type;
      if (isOtherEnum) {
        return null;
      }
      entryType = type;
      reads.push(...item.reads);
      if (isSpread) {
        closePlain();
        parts.push(`${this.parenthesised(item, 9)}.to_vec()`);
        continue;
      }
      plain.push(item.code);
    }
    closePlain();
    const allReads = [...new Set(reads)];
    const type = `vec:${entryType}`;
    if (parts.length === 1) {
      return value(parts[0], type, 9, allReads);
    }
    return value(`[${parts.join(', ')}].concat()`, type, 9, allReads);
  }

  choiceSide(node, context) {
    const inner = unwrap(node);
    const isUndefined = ts.isIdentifier(inner) && inner.text === 'undefined';
    if (isUndefined) {
      return value('None', 'undefined');
    }
    return this.expression(node, context);
  }

  textListValue(node, context) {
    if (node.elements.length === 0) {
      const empty = value('Vec::new()', 'vec:String');
      empty.isEmptyList = true;
      return empty;
    }
    const parts = [];
    const reads = [];
    let plain = [];
    const closePlain = () => {
      if (plain.length > 0) {
        parts.push(`vec![${plain.join(', ')}]`);
      }
      plain = [];
    };
    for (const element of node.elements) {
      if (ts.isSpreadElement(element)) {
        const list = this.expression(element.expression, context);
        if (list.type !== 'vec:String') {
          return null;
        }
        reads.push(...list.reads);
        closePlain();
        let listCode = list.code;
        if (list.isPlace === true) {
          listCode = `${this.parenthesised(list, 9)}.clone()`;
        }
        parts.push(listCode);
        continue;
      }
      const isLiteral = ts.isStringLiteral(element) || ts.isNoSubstitutionTemplateLiteral(element);
      if (isLiteral) {
        plain.push(`${rustString(element.text)}.to_string()`);
        continue;
      }
      let item = this.expression(element, context);
      const isEnum = item.type.startsWith('enum:');
      if (isEnum) {
        item = this.enumText(item);
      }
      if (!isText(item.type)) {
        return null;
      }
      reads.push(...item.reads);
      plain.push(`${this.parenthesised(item, 9)}.to_string()`);
    }
    closePlain();
    const allReads = [...new Set(reads)];
    if (parts.length === 1) {
      return value(parts[0], 'vec:String', 9, allReads);
    }
    return value(`[${parts.join(', ')}].concat()`, 'vec:String', 9, allReads);
  }

  textListEntry(node, context) {
    const target = unwrap(node.expression);
    if (!ts.isIdentifier(target)) {
      return null;
    }
    const binding = context.scope.get(target.text);
    const isTextSignal = binding !== undefined && binding.isHookSignal === true && binding.type === 'vec:String';
    if (!isTextSignal) {
      return null;
    }
    const list = this.expression(node.expression, context);
    const index = this.expression(node.argumentExpression, context);
    const indexCode = this.convert(index, 'usize', `${target.text}'s index`);
    const reads = [...new Set([...list.reads, ...index.reads])];
    const entry = `${this.parenthesised(list, 9)}[${indexCode}]`;
    const text = value(`${entry}.clone()`, 'String', 9, reads);
    text.borrow = `&${entry}`;
    return text;
  }

  elementAccess(node, context) {
    const record = this.enumRecordOf(node.expression, context);
    if (record !== null) {
      return this.enumRecordEntry(record, node.argumentExpression, context);
    }
    const structRecord = this.structRecordEntry(node, context);
    if (structRecord !== null) {
      return structRecord;
    }
    const textEntry = this.textListEntry(node, context);
    if (textEntry !== null) {
      return textEntry;
    }
    const recordEntry = this.recordFieldEntry(node, context);
    if (recordEntry !== null) {
      return recordEntry;
    }
    const index = unwrap(node.argumentExpression);
    const isFixed = ts.isNumericLiteral(index);
    const isOwnedCopyList = isFixed && isEnumListType(this.expression(node.expression, context).type);
    if (!isFixed || isOwnedCopyList) {
      return this.computedEntry(node, context);
    }
    const list = this.expression(node.expression, context);
    const isRows = list.type.startsWith('array:struct:');
    if (!isRows) {
      skip(`element access on a ${list.type}`);
    }
    const struct = list.type.slice('array:struct:'.length);
    const row = value(`&${this.parenthesised(list, 9)}[${index.text}]`, `struct:${struct}`, 8, list.reads);
    row.isRef = true;
    return row;
  }

  computedEntry(node, context) {
    const list = this.expression(node.expression, context);
    const isRows = list.type.startsWith('array:struct:');
    const isConstantCopyList = list.type.startsWith('array:') && isCopyType(list.type.slice('array:'.length));
    const isCopyList = isConstantCopyList || isEnumListType(list.type);
    if (!isRows && !isCopyList) {
      skip(`element access at a computed index on a ${list.type}`);
    }
    const index = this.expression(node.argumentExpression, context);
    if (!isNumber(index.type)) {
      skip(`element access at a ${index.type} index`);
    }
    const indexCode = this.convert(index, 'usize', 'the index');
    const reads = [...new Set([...list.reads, ...index.reads])];
    const entry = `${this.parenthesised(list, 9)}[${indexCode}]`;
    const entryType = listEntryType(list.type);
    if (isCopyList) {
      return value(entry, entryType, 9, reads);
    }
    const row = value(`&${entry}`, entryType, 8, reads);
    row.isRef = true;
    return row;
  }

  structRecordEntry(node, context) {
    const object = unwrap(node.expression);
    if (!ts.isIdentifier(object)) {
      return null;
    }
    const record = context.scope.get(object.text);
    const isRecord = record !== undefined && record.kind === 'struct-record';
    if (!isRecord) {
      return null;
    }
    const key = this.expression(node.argumentExpression, context);
    const isTextKeyed = record.enumType === null;
    if (isTextKeyed) {
      const textKey = value(this.textKeyCode(record, key), 'str', 9, key.reads);
      return this.structRecordCall(record, textKey);
    }
    const keyType = `enum:${record.enumType.name}`;
    if (key.type !== keyType) {
      skip(`${record.name} read with a ${key.type}`);
    }
    return this.structRecordCall(record, key);
  }

  textKeyCode(record, key) {
    if (key.borrow !== undefined) {
      return key.borrow;
    }
    if (key.type === 'str') {
      return key.code;
    }
    if (key.type === 'String') {
      return `&${this.parenthesised(key, 9)}`;
    }
    skip(`${record.name} read with a ${key.type}`);
  }

  recordFieldEntry(node, context) {
    const index = unwrap(node.argumentExpression);
    const isFixed = ts.isNumericLiteral(index);
    if (isFixed) {
      return null;
    }
    const object = this.expression(node.expression, context);
    const isStruct = object.type.startsWith('struct:');
    if (!isStruct) {
      return null;
    }
    const name = object.type.slice('struct:'.length);
    const record = this.recordStructs.get(name);
    if (record === undefined) {
      return null;
    }
    const key = this.expression(node.argumentExpression, context);
    const keyType = `enum:${record.enumType.name}`;
    if (key.type !== keyType) {
      skip(`${name} read with a ${key.type}`);
    }
    const reads = [...new Set([...object.reads, ...key.reads])];
    const code = `${this.parenthesised(object, 9)}.get(${key.code})`;
    const entry = value(code, record.valueType, 9, reads);
    const isStructValue = record.valueType.startsWith('struct:');
    const isListValue = record.valueType.startsWith('array:');
    entry.isRef = isStructValue || isListValue;
    return entry;
  }

  structRecordField(node, context) {
    const object = unwrap(node.expression);
    if (!ts.isIdentifier(object)) {
      return null;
    }
    const record = context.scope.get(object.text);
    const isRecord = record !== undefined && record.kind === 'struct-record';
    if (!isRecord) {
      return null;
    }
    const text = node.name.text;
    const isTextKeyed = record.enumType === null;
    if (isTextKeyed) {
      const textKey = value(rustString(text), 'str');
      return this.structRecordCall(record, textKey);
    }
    const variant = record.enumType.variants[text];
    if (variant === undefined) {
      skip(`${record.name}.${text} names no variant of ${record.enumType.name}`);
    }
    const key = value(`${record.enumType.name}::${variant}`, `enum:${record.enumType.name}`);
    return this.structRecordCall(record, key);
  }

  structRecordCall(record, key) {
    const isImported = record.module !== undefined;
    if (isImported) {
      this.useItem(record.row.path, record.rust);
    }
    const rust = this.structRecordFunction(record);
    const code = `${rust}(${key.code})`;
    const { type, isRef } = recordEntryOf(record);
    let entryType = type;
    if (record.isOptional === true) {
      entryType = `option:${type}`;
    }
    const entry = value(code, entryType, 9, key.reads);
    if (isRef) {
      entry.isRef = true;
    }
    return entry;
  }

  narrowedBinding(node, context) {
    const narrowed = context.narrowed;
    if (narrowed === undefined) {
      return undefined;
    }
    const text = node.getText(this.source);
    return narrowed.get(text);
  }

  identifier(name, context) {
    if (name === 'undefined') {
      skip('undefined value');
    }
    const binding = context.scope.get(name);
    const isStateFn = binding !== undefined && binding.kind === 'state-fn';
    if (isStateFn) {
      if (binding.row !== undefined) {
        this.useItem(binding.row.path, binding.rust);
      }
      return value(`${binding.rust}()`, binding.type, 9);
    }
    if (binding === undefined) {
      skip(`unknown name ${name}`);
    }
    return this.read(binding, context, name);
  }

  read(binding, context, name) {
    switch (binding.kind) {
      case 'const': {
        this.useConstant(binding);
        const constant = value(binding.rust, binding.type);
        constant.isRef = binding.isSlice === true || binding.isRef === true;
        constant.number = binding.number;
        return constant;
      }
      case 'local': {
        binding.used = true;
        let precedence = 9;
        if (binding.isDeref) {
          precedence = 8;
        }
        const local = value(binding.rust, binding.type, precedence, binding.reads ?? []);
        local.isRef = binding.isRef === true;
        local.isWhole = binding.isWhole === true;
        local.isPosition = binding.isPosition === true;
        local.floatKey = binding.floatKey;
        return local;
      }
      case 'field':
        return value(binding.code, binding.type, 9, []);
      case 'computed':
        return this.computedRead(binding, context);
      case 'item': {
        const row = value(binding.rust, `struct:${binding.struct}`);
        row.isRef = true;
        return row;
      }
      case 'state':
        return this.readState(binding, context);
      case 'derived':
        return this.readDerived(binding, context);
      case 'swap-derived':
        return this.readSwapDerived(binding, context);
      case 'row-derived':
        return this.readRowDerived(binding, context);
      case 'class-prop':
        return this.readClassProp(binding, context);
      default:
        skip(`${name} used as a value (${binding.kind})`);
    }
  }

  computedRead(binding, context) {
    let computer = binding.computer;
    const isImported = binding.module !== undefined;
    if (isImported) {
      computer = { ...computer, module: binding.module, row: binding.row };
    }
    return this.functionCall(computer, [], context);
  }

  readState(binding, context) {
    const isCapturedInRow = context.mode === 'list' && binding.isCaptured === true;
    const isOutside = context.mode === 'function' || context.mode === 'list';
    if (isOutside && !isCapturedInRow) {
      skip(`${binding.rust} read outside the component body`);
    }
    if (binding.isCaptured === true) {
      binding.used = true;
    }
    if (!this.isLeptos) {
      return value(`${binding.rust}()`, binding.type, 9, [binding.rust]);
    }
    const isHandler = context.mode === 'handler';
    const isEffectBody = context.isEffectBody === true;
    const isUntracked = isHandler && !isEffectBody;
    let method = 'get';
    if (isUntracked) {
      method = 'get_untracked';
    }
    return value(`${binding.rust}.${method}()`, binding.type, 9, [binding.rust]);
  }

  readClassProp(binding, context) {
    if (context.mode === 'function' || context.mode === 'list') {
      skip('className read outside the component body');
    }
    binding.used = true;
    if (!this.isLeptos) {
      return value(binding.rust, 'String', 9, []);
    }
    return value(`${binding.rust}()`, 'String', 9, ['class']);
  }

  readSwapDerived(binding, context) {
    const frame = context.frame;
    frame.swapDerived ??= new Map();
    const known = frame.swapDerived.get(binding.rust);
    if (known !== undefined) {
      return known;
    }
    const item = this.expression(binding.node, context);
    frame.taken.add(binding.rust);
    frame.lines.push(`let ${binding.rust} = ${item.code};`);
    const local = value(binding.rust, item.type, 9, item.reads);
    if (item.isRef === true) {
      local.isRef = true;
    }
    frame.swapDerived.set(binding.rust, local);
    return local;
  }

  readRowDerived(binding, context) {
    const frame = context.frame;
    frame.rowDerived ??= new Map();
    const known = frame.rowDerived.get(binding.rust);
    if (known !== undefined) {
      return known;
    }
    const item = this.expression(binding.node, context);
    frame.taken.add(binding.rust);
    frame.lines.push(`let ${binding.rust} = move || ${item.code};`);
    this.swapDerivedSources.push({ binding: binding.source, frame: binding.source.frame });
    const local = value(`${binding.rust}()`, item.type, 9, item.reads);
    frame.rowDerived.set(binding.rust, local);
    return local;
  }

  readDerived(binding, context) {
    const isRowValue = context.mode === 'list' && binding.inRow === true;
    const isOutside = context.mode === 'function' || context.mode === 'list';
    if (isOutside && !isRowValue) {
      skip(`${binding.rust} read outside the component body`);
    }
    const isInEffect = context.effect !== undefined;
    if (isInEffect) {
      this.swapDerivedSources.push({ binding, frame: binding.frame });
      return value(binding.rust, binding.type, 9, binding.reads);
    }
    const reader = this.derivingFrom ?? null;
    if (reader === null) {
      binding.isRead = true;
    } else {
      binding.readers ??= new Set();
      binding.readers.add(reader);
    }
    let code = `${binding.rust}()`;
    if (!this.isLeptos) {
      code = binding.rust;
    }
    const derived = value(code, binding.type, 9, binding.reads);
    derived.isWhole = binding.isWhole === true;
    return derived;
  }

  prefix(node, context) {
    const operand = this.expression(node.operand, context);
    if (node.operator === K.ExclamationToken) {
      const isTextTest = isText(operand.type);
      if (isTextTest) {
        return value(`${this.parenthesised(operand, 9)}.is_empty()`, 'bool', 9, operand.reads);
      }
      if (operand.type !== 'bool') {
        skip(`! on a ${operand.type}`);
      }
      return value(`!${this.parenthesised(operand, 8)}`, 'bool', 8, operand.reads);
    }
    if (node.operator === K.MinusToken) {
      if (!isNumber(operand.type)) {
        skip(`- on a ${operand.type}`);
      }
      return value(`-${this.parenthesised(operand, 8)}`, operand.type, 8, operand.reads);
    }
    skip(`prefix operator ${K[node.operator]}`);
  }

  binary(node, context) {
    const isFallback = node.operatorToken.kind === K.QuestionQuestionToken;
    if (isFallback) {
      return this.fallback(node, context);
    }
    const absenceTest = this.absenceTest(node, context);
    if (absenceTest !== null) {
      return absenceTest;
    }
    const operator = OPERATORS[node.operatorToken.kind];
    if (operator === undefined) {
      skip(`operator ${K[node.operatorToken.kind]}`);
    }
    const precedence = PRECEDENCE[operator];
    const left = this.expression(node.left, context);
    const right = this.expression(node.right, context);
    const reads = readsOf(left, right);
    const isLogical = operator === '&&' || operator === '||';
    if (isLogical) {
      const areBooleans = left.type === 'bool' && right.type === 'bool';
      if (!areBooleans) {
        skip(`${operator} between ${left.type} and ${right.type}`);
      }
      return value(this.joined(left, operator, right, precedence), 'bool', precedence, reads);
    }
    const isComparison = precedence === 3;
    const emptyTest = this.emptyTextTest(left, operator, right, reads);
    if (emptyTest !== null) {
      return emptyTest;
    }
    const emptyList = this.emptyListTest(left, operator, right, reads);
    if (emptyList !== null) {
      return emptyList;
    }
    const optional = this.optionalComparison(node, left, operator, right, precedence, reads);
    if (optional !== null) {
      return optional;
    }
    if (isComparison) {
      const variants = this.variantSides(node, left, right);
      const pair = this.comparable(variants[0], variants[1]);
      return value(this.joined(pair[0], operator, pair[1], precedence), 'bool', precedence, reads);
    }
    const areNumbers = isNumber(left.type) && isNumber(right.type);
    if (!areNumbers) {
      skip(`${operator} between ${left.type} and ${right.type}`);
    }
    if (operator === '/') {
      return this.division(left, right, precedence, reads);
    }
    const pair = this.comparable(left, right);
    return value(this.joined(pair[0], operator, pair[1], precedence), pair[0].type, precedence, reads);
  }

  optionalComparison(node, left, operator, right, precedence, reads) {
    const isEquality = operator === '==' || operator === '!=';
    const isLeftOptional = left.type.startsWith('option:');
    const isRightOptional = right.type.startsWith('option:');
    const isOneOptional = isLeftOptional !== isRightOptional;
    const isOptionalEquality = isEquality && isOneOptional;
    if (!isOptionalEquality) {
      return null;
    }
    let optional = left;
    let other = right;
    let otherNode = node.right;
    if (isRightOptional) {
      optional = right;
      other = left;
      otherNode = node.left;
    }
    const inner = optional.type.slice('option:'.length);
    let optionalCode = this.parenthesised(optional, 9);
    const isTextInner = inner === 'String' && isText(other.type);
    if (isTextInner) {
      optionalCode = `${optionalCode}.as_deref()`;
    }
    const otherCode = this.optionalComparisonSide(inner, other, otherNode, node);
    const optionalSide = value(optionalCode, optional.type, 9);
    const someSide = value(`Some(${otherCode})`, optional.type, 9);
    return value(this.joined(optionalSide, operator, someSide, precedence), 'bool', precedence, reads);
  }

  optionalComparisonSide(inner, other, otherNode, node) {
    const isEnumInner = inner.startsWith('enum:');
    const isVariantText = isEnumInner && isTextLiteral(unwrap(otherNode));
    if (isVariantText) {
      return this.enumValue(inner, otherNode, node.getText(this.source));
    }
    const isTextInner = inner === 'String' && isText(other.type);
    if (isTextInner) {
      if (other.type === 'String') {
        return `${this.parenthesised(other, 9)}.as_str()`;
      }
      return other.code;
    }
    if (other.type !== inner) {
      skip(`comparison between option:${inner} and ${other.type}`);
    }
    return other.code;
  }

  absenceTest(node, context) {
    const absence = absenceTestOf(node);
    if (absence === null) {
      return null;
    }
    const subject = this.expression(absence.node, context);
    const isOptional = subject.type.startsWith('option:');
    if (!isOptional) {
      skip(`${node.getText(this.source)} on a ${subject.type}`);
    }
    let method = 'is_none';
    if (absence.isPresent) {
      method = 'is_some';
    }
    return value(`${this.parenthesised(subject, 9)}.${method}()`, 'bool', 9, subject.reads);
  }

  division(left, right, precedence, reads) {
    const dividend = this.floatLiteral(numberOfLength(left));
    const divisor = this.floatLiteral(numberOfLength(right));
    return value(this.joined(dividend, '/', divisor, precedence), 'f64', precedence, reads);
  }

  fallback(node, context) {
    const left = this.expression(node.left, context);
    const isOptional = left.type.startsWith('option:');
    if (!isOptional) {
      skip(`?? on a ${left.type}`);
    }
    const inner = left.type.slice('option:'.length);
    const right = this.expression(node.right, context);
    const isBorrowedRow = left.isRef === true && inner.startsWith('struct:');
    let fallbackCode = this.convert(right, inner, `?? after ${node.left.getText(this.source)}`);
    const needsBorrow = isBorrowedRow && right.isRef !== true;
    if (needsBorrow) {
      fallbackCode = `&${this.parenthesised(right, 9)}`;
    }
    const reads = readsOf(left, right);
    const result = value(`${this.parenthesised(left, 9)}.unwrap_or(${fallbackCode})`, inner, 9, reads);
    if (isBorrowedRow) {
      result.isRef = true;
    }
    return result;
  }

  variantSides(node, left, right) {
    const isLeftEnum = left.type.startsWith('enum:');
    const isRightText = isTextLiteral(unwrap(node.right));
    const isRightVariant = isLeftEnum && isRightText;
    if (isRightVariant) {
      const code = this.enumValue(left.type, node.right, node.getText(this.source));
      return [left, value(code, left.type)];
    }
    const isRightEnum = right.type.startsWith('enum:');
    const isLeftText = isTextLiteral(unwrap(node.left));
    const isLeftVariant = isRightEnum && isLeftText;
    if (isLeftVariant) {
      const code = this.enumValue(right.type, node.left, node.getText(this.source));
      return [value(code, right.type), right];
    }
    return [left, right];
  }

  emptyListTest(left, operator, right, reads) {
    const list = left.lengthOf;
    const isZeroRight = right.code === '0';
    const isListLength = list !== undefined && isZeroRight;
    if (!isListLength) {
      return null;
    }
    const test = `${this.parenthesised(list, 9)}.is_empty()`;
    if (operator === '==') {
      return value(test, 'bool', 9, reads);
    }
    const isNotEmpty = operator === '>' || operator === '!=';
    if (!isNotEmpty) {
      return null;
    }
    return value(`!${test}`, 'bool', 8, reads);
  }

  emptyTextTest(left, operator, right, reads) {
    const isEquality = operator === '==' || operator === '!=';
    const isEmptyRight = right.code === '""';
    const isTextLeft = isText(left.type);
    const isEmptyTest = isEquality && isEmptyRight && isTextLeft;
    if (!isEmptyTest) {
      return null;
    }
    const test = `${this.parenthesised(left, 9)}.is_empty()`;
    if (operator === '==') {
      return value(test, 'bool', 9, reads);
    }
    return value(`!${test}`, 'bool', 8, reads);
  }

  comparable(left, right) {
    if (left.type === right.type) {
      return [left, right];
    }
    const isRightCountLiteral = left.type === 'usize' && isWholeLiteral(right);
    if (isRightCountLiteral) {
      return [left, value(right.code, 'usize', right.precedence, right.reads)];
    }
    const isLeftCountLiteral = right.type === 'usize' && isWholeLiteral(left);
    if (isLeftCountLiteral) {
      return [value(left.code, 'usize', left.precedence, left.reads), right];
    }
    const isLeftLength = left.type === 'usize' && right.type === 'i32';
    if (isLeftLength) {
      return [lengthAsNumber(left), right];
    }
    const isRightLength = left.type === 'i32' && right.type === 'usize';
    if (isRightLength) {
      return [left, lengthAsNumber(right)];
    }
    const areNumbers = isNumber(left.type) && isNumber(right.type);
    if (areNumbers) {
      const widen = (item) => {
        if (item.type === 'f64') {
          return item;
        }
        return this.widenedToFloat(item);
      };
      return [widen(left), widen(right)];
    }
    const areTexts = isText(left.type) && isText(right.type);
    if (areTexts) {
      return [left, right];
    }
    skip(`comparison between ${left.type} and ${right.type}`);
  }

  joined(left, operator, right, precedence) {
    const isComparison = precedence === 3;
    let leftPrecedence = precedence;
    if (isComparison) {
      leftPrecedence = precedence + 1;
    }
    let leftCode = this.parenthesised(left, leftPrecedence);
    const isCastBeforeLess = left.isCast === true && operator.startsWith('<');
    if (isCastBeforeLess) {
      leftCode = `(${leftCode})`;
    }
    const rightCode = this.parenthesised(right, precedence + 1);
    return `${leftCode} ${operator} ${rightCode}`;
  }

  template(node, context) {
    let text = formatText(node.head.text);
    const args = [];
    const parts = [value('', 'str')];
    for (const span of node.templateSpans) {
      let item = this.expression(span.expression, context);
      const isEnum = item.type.startsWith('enum:');
      if (isEnum) {
        item = this.enumText(item);
      }
      const isFloat = item.type === 'f64';
      if (isFloat) {
        this.useCrate('progress::number_text');
        item = value(`number_text(${item.code})`, 'String', 9, item.reads);
      }
      parts.push(item);
      const isPrintable = isText(item.type) || isNumber(item.type) || item.type === 'char';
      if (!isPrintable) {
        skip(`template with a ${item.type}`);
      }
      const isName = /^[a-z_][a-z0-9_]*$/.test(item.code);
      if (isName) {
        text += `{${item.code}}`;
      } else {
        text += '{}';
        args.push(item.code);
      }
      text += formatText(span.literal.text);
    }
    const reads = readsOf(...parts);
    const argText = argumentsText(args);
    return value(`format!("${text}"${argText})`, 'String', 9, reads);
  }

  property(node, context) {
    const name = node.name.text;
    const target = unwrap(node.expression);
    const changed = this.changedValue(target, name, context);
    if (changed !== null) {
      return changed;
    }
    if (ts.isIdentifier(target)) {
      const narrowed = this.narrowedBinding(target, context);
      const isMember = narrowed !== undefined && narrowed.kind === 'item';
      let binding = context.scope.get(target.text);
      if (isMember) {
        binding = narrowed;
      }
      const isItem = binding !== undefined && binding.kind === 'item';
      if (isItem) {
        return this.itemField(binding, name);
      }
      const isState = binding !== undefined && binding.kind === 'local' && String(binding.type).startsWith('state:');
      if (isState) {
        return this.stateField(binding, name);
      }
      const isStateSignal = binding !== undefined && binding.kind === 'state' && String(binding.type).startsWith('state:');
      if (isStateSignal) {
        return this.sessionStateField(binding, name, context);
      }
      const isVariant = binding !== undefined && binding.kind === 'action-variant';
      if (isVariant) {
        const field = binding.fields.get(name);
        const isCopied = isCopyType(field.type);
        if (isCopied) {
          return value(`*${field.rust}`, field.type, 8);
        }
        const borrowed = value(field.rust, field.type, 9);
        borrowed.isRef = true;
        return borrowed;
      }
      const isKeyEvent = binding !== undefined && binding.type === KEYBOARD_EVENT;
      if (isKeyEvent) {
        return this.keyEventField(binding, name);
      }
      const isPointerEvent = binding !== undefined && binding.type === POINTER_EVENT;
      if (isPointerEvent) {
        return this.pointerEventField(binding, name);
      }
      const glyphFunction = glyphFunctionOfBinding(binding);
      const isGlyph = glyphFunction !== null;
      if (isGlyph) {
        if (name !== 'key') {
          skip(`${target.text}.${name} drawn outside its swap`);
        }
        return this.read(binding, context, target.text);
      }
      const isGlyphRow = binding !== undefined && binding.kind === 'glyph-row';
      if (isGlyphRow) {
        if (name !== 'key') {
          skip(`${target.text}.${name} read as a value`);
        }
        return value(binding.rust, 'str');
      }
    }
    const recordField = this.structRecordField(node, context);
    if (recordField !== null) {
      return recordField;
    }
    const object = this.expression(node.expression, context);
    if (name === 'length') {
      const isPassing = object.type.startsWith('passing:');
      if (isPassing) {
        return value(`${this.parenthesised(object, 9)}.count()`, 'usize', 9, object.reads);
      }
      const isArray = object.type.startsWith('array:');
      if (isArray) {
        return value(`${object.code}.len()`, 'usize', 9, object.reads);
      }
      const isOwnedList = object.type.startsWith('vec:');
      if (isOwnedList) {
        const length = value(`${this.parenthesised(object, 9)}.len()`, 'usize', 9, object.reads);
        length.lengthOf = object;
        return length;
      }
      const isTextLength = isText(object.type);
      if (isTextLength) {
        const units = `${this.parenthesised(object, 9)}.encode_utf16().count()`;
        return value(units, 'usize', 9, object.reads);
      }
    }
    const isStruct = object.type.startsWith('struct:');
    if (isStruct) {
      return this.structField(object, name);
    }
    const isOptionalRow = object.type.startsWith('option:struct:');
    const isChained = node.questionDotToken !== undefined;
    if (isOptionalRow && isChained) {
      return this.optionalField(object, name);
    }
    skip(`property ${name} of a ${object.type}`);
  }

  optionalField(object, name) {
    const structName = object.type.slice('option:struct:'.length);
    const fields = this.structs.get(structName);
    const field = fields?.get(name);
    if (field === undefined) {
      skip(`no field ${name} on ${structName}`);
    }
    if (!isCopyType(field.type)) {
      skip(`${name} of an optional ${structName} as a ${field.type}`);
    }
    field.isRead = true;
    const row = localName(structName);
    let subject = this.parenthesised(object, 9);
    const isOwnedRow = object.isRef !== true;
    if (isOwnedRow) {
      subject = `${subject}.as_ref()`;
    }
    const code = `${subject}.map(|${row}| ${row}.${field.rust})`;
    return value(code, `option:${field.type}`, 9, object.reads);
  }

  changedValue(target, name, context) {
    const isElement = ts.isPropertyAccessExpression(target) && ts.isIdentifier(target.expression);
    if (!isElement) {
      return null;
    }
    const binding = context.scope.get(target.expression.text);
    const isChange = binding !== undefined && binding.kind === 'change-event';
    if (!isChange) {
      return null;
    }
    const element = target.name.text;
    const readsValue = name === 'value' && (element === 'currentTarget' || element === 'target');
    if (!readsValue) {
      skip(`change event read as ${element}.${name}`);
    }
    return value(`${binding.rust}.clone()`, 'String');
  }

  structField(object, name) {
    const structName = object.type.slice('struct:'.length);
    const fields = this.structs.get(structName);
    const field = fields?.get(name);
    if (field === undefined) {
      skip(`no field ${name} on ${structName}`);
    }
    field.isRead = true;
    let receiver = this.parenthesised(object, 9);
    const borrowed = /^&([A-Z][A-Z0-9_]*\[[a-z_][a-z0-9_]*\])$/.exec(object.code);
    if (borrowed !== null) {
      receiver = borrowed[1];
    }
    const fieldValue = value(`${receiver}.${field.rust}`, field.type, 9, object.reads);
    fieldValue.isRef = field.type.startsWith('array:');
    return fieldValue;
  }

  itemField(binding, name) {
    const fields = this.structs.get(binding.struct);
    const field = fields.get(name);
    if (field === undefined) {
      skip(`no field ${name} on ${binding.struct}`);
    }
    field.isRead = true;
    return value(`${binding.rust}.${field.rust}`, field.type);
  }

  call(node, context) {
    const callee = unwrap(node.expression);
    if (ts.isIdentifier(callee)) {
      return this.namedCall(callee.text, node.arguments, context);
    }
    const isMath = ts.isPropertyAccessExpression(callee) && ts.isIdentifier(callee.expression) && callee.expression.text === 'Math';
    if (isMath) {
      return this.mathCall(callee.name.text, node.arguments, context);
    }
    if (ts.isPropertyAccessExpression(callee)) {
      return this.methodCall(callee, node.arguments, context);
    }
    skip(`call of ${kindName(callee)}`);
  }

  mathCall(name, args, context) {
    const isRounding = MATH_ROUNDINGS.has(name);
    if (isRounding) {
      return this.mathRounding(name, args, context);
    }
    const isPair = name === 'max' || name === 'min';
    if (!isPair) {
      skip(`Math.${name}`);
    }
    if (args.length !== 2) {
      skip(`Math.${name} of ${args.length} values`);
    }
    const first = this.expression(args[0], context);
    const second = this.expression(args[1], context);
    const areNumbers = isNumber(first.type) && isNumber(second.type);
    if (!areNumbers) {
      skip(`Math.${name} of a ${first.type} and a ${second.type}`);
    }
    let type = first.type;
    const isWidened = first.type !== second.type;
    const areWhole = isWholeNumber(first) && isWholeNumber(second);
    const hasInteger = first.type === 'i32' || second.type === 'i32';
    const staysWhole = isWidened && areWhole && hasInteger;
    if (isWidened) {
      type = 'f64';
    }
    if (staysWhole) {
      type = 'i32';
    }
    const firstCode = this.convert(first, type, `Math.${name}`);
    const secondCode = this.convert(second, type, `Math.${name}`);
    let receiver = firstCode;
    const isConverted = firstCode !== first.code;
    const isNegative = firstCode.startsWith('-');
    const isCast = isConverted && firstCode.includes(' as ');
    if (!isConverted) {
      receiver = this.parenthesised(first, 9);
    }
    const needsParentheses = isNegative || isCast;
    if (needsParentheses) {
      receiver = `(${firstCode})`;
    }
    const reads = [...new Set([...first.reads, ...second.reads])];
    return value(`${receiver}.${name}(${secondCode})`, type, 9, reads);
  }

  mathRounding(name, args, context) {
    if (args.length !== 1) {
      skip(`Math.${name} of ${args.length} values`);
    }
    const number = this.expression(args[0], context);
    if (!isNumber(number.type)) {
      skip(`Math.${name} of a ${number.type}`);
    }
    const isWhole = number.type !== 'f64';
    const isWholeAbs = isWhole && name === 'abs';
    const isCountAbs = isWholeAbs && number.type === 'usize';
    if (isCountAbs) {
      skip(`Math.abs of a usize`);
    }
    const isSigned = number.type === 'i32';
    if (isWholeAbs && isSigned) {
      const receiver = this.parenthesised(number, 9);
      return value(`${receiver}.abs()`, number.type, 9, number.reads);
    }
    if (isWhole) {
      return number;
    }
    if (name === 'round') {
      const sum = this.parenthesised(number, PRECEDENCE['+']);
      const half = `(${sum} + 0.5)`;
      const rounded = value(`${half}.floor()`, 'f64', 9, number.reads);
      rounded.isWhole = true;
      return rounded;
    }
    const receiver = this.parenthesised(number, 9);
    const rounded = value(`${receiver}.${name}()`, 'f64', 9, number.reads);
    rounded.isWhole = name !== 'abs';
    return rounded;
  }

  namedCall(name, args, context) {
    if (name === 'Number') {
      const [argument] = args;
      const item = this.expression(argument, context);
      if (item.type === 'bool') {
        return value(`i32::from(${item.code})`, 'i32', 9, item.reads);
      }
      if (isNumber(item.type)) {
        return item;
      }
      skip(`Number of a ${item.type}`);
    }
    if (name === 'String') {
      const [argument] = args;
      const item = this.expression(argument, context);
      return value(`${this.parenthesised(item, 9)}.to_string()`, 'String', 9, item.reads);
    }
    const binding = context.scope.get(name);
    if (binding === undefined) {
      skip(`calls the unknown ${name}`);
    }
    if (binding.kind === 'cn') {
      return this.cnCall(args, context);
    }
    if (binding.kind === 'fn') {
      return this.functionCall(binding, args, context);
    }
    if (binding.kind === 'lib-fn') {
      return this.libraryCall(binding, args, context);
    }
    if (binding.kind === 'session-act') {
      return this.sessionAct(binding, args, context);
    }
    if (binding.kind === 'handler') {
      return this.handlerCall(binding, args, context);
    }
    if (binding.kind === 'hook-method') {
      return this.hookMethodCall(binding, args, context);
    }
    if (binding.kind === 'press') {
      return this.pressCall(binding, args, context);
    }
    if (binding.kind === 'callback-prop') {
      return this.callbackPropCall(binding, args, context);
    }
    skip(`calls ${name} (${binding.kind})`);
  }

  libraryCall(binding, args, context) {
    const isTooMany = args.length > binding.params.length;
    const leftOut = binding.params.slice(args.length);
    const leavesOutRequired = leftOut.some((type) => !type.startsWith('option:'));
    if (isTooMany || leavesOutRequired) {
      skip(`${binding.rust} called with ${args.length} arguments`);
    }
    const codes = [];
    const reads = [];
    let ownsResult = false;
    for (const [index, argument] of args.entries()) {
      const item = this.expression(argument, context);
      reads.push(...item.reads);
      const type = binding.params[index];
      const isLentText = index === binding.lends && item.type === 'String';
      if (isLentText) {
        codes.push(lentCode(item, this.parenthesised(item, 9)));
        ownsResult = true;
        continue;
      }
      codes.push(this.convert(item, type, `${binding.rust}'s argument`));
    }
    for (const _type of leftOut) {
      codes.push('None');
    }
    this.useItem(binding.row.path, binding.rust);
    const code = `${binding.rust}(${codes.join(', ')})`;
    if (ownsResult) {
      return value(`${code}.to_string()`, 'String', 9, [...new Set(reads)]);
    }
    return value(code, binding.returns, 9, [...new Set(reads)]);
  }

  cnCall(args, context) {
    this.useCrate('cn');
    const parts = [];
    const reads = [];
    for (const argument of args) {
      const conditional = this.conditionalClass(argument, context);
      if (conditional !== null) {
        reads.push(...conditional.reads);
        parts.push(conditional.code);
        continue;
      }
      const item = this.expression(argument, context);
      reads.push(...item.reads);
      if (item.type === 'str') {
        parts.push(item.code);
        continue;
      }
      if (item.type === 'String') {
        parts.push(`&${this.parenthesised(item, 9)}`);
        continue;
      }
      const isOptionalClass = item.type === 'option:str';
      if (isOptionalClass) {
        parts.push(`${this.parenthesised(item, 9)}.unwrap_or_default()`);
        continue;
      }
      skip(`cn of a ${item.type}`);
    }
    return value(`cn(&[${parts.join(', ')}])`, 'String', 9, [...new Set(reads)]);
  }

  conditionalClass(argument, context) {
    const inner = unwrap(argument);
    const isAnd = ts.isBinaryExpression(inner) && inner.operatorToken.kind === K.AmpersandAmpersandToken;
    if (!isAnd) {
      return null;
    }
    const flag = this.expression(inner.left, context);
    if (flag.type !== 'bool') {
      skip(`cn of && on a ${flag.type}`);
    }
    const classes = this.expression(inner.right, context);
    if (classes.type !== 'str') {
      skip(`cn of && giving a ${classes.type}`);
    }
    const helper = this.classWhenHelper();
    const reads = [...new Set([...flag.reads, ...classes.reads])];
    return value(`${helper}(${flag.code}, ${classes.code})`, 'str', 9, reads);
  }

  classWhenHelper() {
    if (this.classWhenName !== undefined) {
      return this.classWhenName;
    }
    const name = this.helperName('class_when');
    const lines = [
      `fn ${name}(is_set: bool, class: &'static str) -> &'static str {`,
      '    if is_set {',
      '        return class;',
      '    }',
      '    ""',
      '}',
    ];
    this.helpers.push(lines.join('\n'));
    this.classWhenName = name;
    return name;
  }

  functionCall(binding, args, context) {
    const items = args.map((argument) => this.expression(argument, context));
    this.markFloatParams(binding, items);
    this.translateFunction(binding);
    const isImported = binding.module !== undefined;
    if (isImported) {
      this.useItem(binding.row.path, binding.rust);
    }
    if (args.length !== binding.params.length) {
      skip(`${binding.rust} called with ${args.length} arguments`);
    }
    const codes = [];
    const reads = [];
    for (let index = 0; index < args.length; index++) {
      const item = items[index];
      reads.push(...item.reads);
      const param = binding.params[index];
      const isLent = param.isBorrowed === true && item.type === param.type;
      if (isLent) {
        codes.push(lentCode(item, this.parenthesised(item, 9)));
        continue;
      }
      this.checkHandedOn(item, param);
      const isPlaceNumber = param.isPlace === true && item.type === 'i32';
      if (isPlaceNumber) {
        codes.push(`usize::try_from(${item.code}).unwrap_or_default()`);
        continue;
      }
      codes.push(this.floatArgument(binding, index, item, param));
    }
    const result = value(`${binding.rust}(${codes.join(', ')})`, binding.returnType, 9, [...new Set(reads)]);
    if (binding.returnsRef === true) {
      result.isRef = true;
    }
    return result;
  }

  floatParamKey(binding, index) {
    return `${this.fileKey}:${binding.rust}.${index}`;
  }

  floatArgument(binding, index, item, param) {
    try {
      return this.argument(item, param.type, binding.rust);
    } catch (error) {
      const isLocal = binding.node !== undefined && binding.module === undefined;
      const isWholeParam = param.type === 'i32' || param.type === 'option:i32';
      const isFloat = item.type === 'f64' || item.type === 'option:f64';
      const isWidening = error instanceof Skip && isLocal && isWholeParam && isFloat;
      if (!isWidening) {
        throw error;
      }
      this.widen(this.floatParamKey(binding, index));
      throw error;
    }
  }

  checkHandedOn(item, param) {
    const isFloatParam = param.type === 'f64' || param.type === 'option:f64';
    const isWhole = item.type === 'i32' || item.type === 'option:i32';
    const isHandedOn = isFloatParam && isWhole && item.floatKey !== undefined;
    if (isHandedOn) {
      this.widen(item.floatKey);
    }
  }

  widen(key) {
    if (this.floatParamKeys.has(key)) {
      return;
    }
    throw new FloatParam(key);
  }

  floatPropKey(node, name) {
    return `${this.fileKey}:${node.name.text}.${name}`;
  }

  markFloatParams(binding, items) {
    const isLocal = binding.node !== undefined && binding.translated !== true;
    if (!isLocal) {
      return;
    }
    binding.floatParams ??= new Set();
    const parameters = binding.node.parameters;
    for (let index = 0; index < items.length; index++) {
      const parameter = parameters[index];
      let typeNode = parameter?.type;
      const optional = optionalInner(typeNode);
      if (optional !== null) {
        typeNode = optional;
      }
      const isNumberParameter = typeNode !== undefined && typeNode.kind === K.NumberKeyword;
      const isFloat = items[index].type === 'f64' || items[index].type === 'option:f64';
      const takesFloat = isNumberParameter && isFloat;
      if (takesFloat) {
        binding.floatParams.add(index);
      }
    }
  }

  argument(item, type, owner) {
    const isLentEnumList = type.startsWith('array:enum:') && item.type === `vec:${type.slice('array:'.length)}`;
    if (isLentEnumList) {
      return `&${this.parenthesised(item, 9)}`;
    }
    const isText = type === 'str';
    const isBorrowedText = isText && item.type === 'String' && item.isRef === true;
    if (isBorrowedText) {
      return item.code;
    }
    if (isText && item.type === 'String') {
      return `&${this.parenthesised(item, 9)}`;
    }
    const isSameType = item.type === type;
    const isCopiedStruct = isSameType && type.startsWith('struct:') && this.isStateCopy(type.slice('struct:'.length));
    if (isCopiedStruct) {
      return copiedCode(item, this.parenthesised(item, 8));
    }
    const isSessionValue = type.startsWith('state:') || type.startsWith('action:');
    const isBorrowed = type.startsWith('struct:') || type.startsWith('array:struct:') || isSessionValue;
    const isHandedOn = isSameType && isSessionValue && item.isRef === true;
    if (isHandedOn) {
      return item.code;
    }
    const needsBorrow = isSameType && isBorrowed && item.isRef !== true;
    if (needsBorrow) {
      return `&${this.parenthesised(item, 9)}`;
    }
    return this.convert(item, type, `${owner}'s argument`);
  }

  handlerCall(binding, args, context) {
    if (context.mode !== 'handler') {
      skip(`handler ${binding.rust} called outside a handler`);
    }
    if (binding.isCaptured === true) {
      binding.used = true;
    }
    if (args.length !== binding.params.length) {
      skip(`${binding.rust} called with ${args.length} arguments`);
    }
    const codes = [];
    for (let index = 0; index < args.length; index++) {
      const item = this.expression(args[index], context);
      codes.push(this.convert(item, binding.params[index].type, binding.rust));
    }
    return value(`${binding.rust}(${codes.join(', ')})`, 'unit');
  }

  rowIndexMap(rows, argument, context) {
    const mapper = unwrap(argument);
    const indexName = mapper.parameters[1].name.text;
    const rust = localName(indexName);
    const scope = new Scope(context.scope);
    scope.set(indexName, { kind: 'local', rust, type: 'usize' });
    const item = this.expression(mapper.body, { ...context, scope });
    if (!isCopyType(item.type)) {
      skip(`map of row places to a ${item.type}`);
    }
    const range = `(0..${this.parenthesised(rows, 9)}.len())`;
    let closure = `|${rust}| ${item.code}`;
    const called = new RegExp(`^([a-z_][a-z0-9_]*)\\(${rust}\\)$`).exec(item.code);
    if (called !== null) {
      closure = called[1];
    }
    const code = `${range}.map(${closure}).collect::<Vec<${rustType(item.type)}>>()`;
    return value(code, `vec:${item.type}`, 9, rows.reads);
  }

  rowTextsMap(rows, argument, context) {
    const mapper = unwrap(argument);
    const isArrow = ts.isArrowFunction(mapper) && mapper.parameters.length === 1;
    if (!isArrow) {
      skip('map of rows without a one-parameter arrow');
    }
    const [parameter] = mapper.parameters;
    const isNamed = ts.isIdentifier(parameter.name);
    const isExpressionBody = ts.isExpression(mapper.body);
    const isPlain = isNamed && isExpressionBody;
    if (!isPlain) {
      skip('map of rows with a pattern or a block');
    }
    const rust = localName(parameter.name.text);
    const scope = new Scope(context.scope);
    const rowType = rows.type.slice('array:'.length);
    scope.set(parameter.name.text, { kind: 'local', rust, type: rowType, isRef: true });
    const item = this.expression(mapper.body, { ...context, scope });
    if (!isText(item.type)) {
      skip(`map of rows to a ${item.type}`);
    }
    const text = `${this.parenthesised(item, 9)}.to_string()`;
    const code = `${rows.code}.iter().map(|${rust}| ${text}).collect::<Vec<String>>()`;
    return value(code, 'vec:String', 9, rows.reads);
  }

  textListIncludes(list, argument, context) {
    const item = this.expression(argument, context);
    const reads = [...new Set([...list.reads, ...item.reads])];
    const receiver = this.parenthesised(list, 9);
    if (item.type === 'String') {
      return value(`${receiver}.contains(&${this.parenthesised(item, 9)})`, 'bool', 9, reads);
    }
    if (item.type !== 'str') {
      skip(`includes of a ${item.type} on a list of texts`);
    }
    return value(`${receiver}.iter().any(|entry| entry == ${item.code})`, 'bool', 9, reads);
  }

  listFill(list, argument, context) {
    const mapper = unwrap(argument);
    const item = this.expression(mapper.body, context);
    if (!isCopyType(item.type)) {
      skip(`list filled with a ${item.type}`);
    }
    const reads = [...new Set([...list.reads, ...item.reads])];
    const code = `vec![${item.code}; ${this.parenthesised(list, 9)}.len()]`;
    return value(code, `vec:${item.type}`, 9, reads);
  }

  enumListFilter(list, argument, context) {
    const test = unwrap(argument);
    const isArrow = ts.isArrowFunction(test) && test.parameters.length === 1;
    const isNamed = isArrow && ts.isIdentifier(test.parameters[0].name);
    if (!isNamed || !ts.isExpression(test.body)) {
      skip('filter of an enum list without a one-name arrow');
    }
    const entryType = listEntryType(list.type);
    const rust = localName(test.parameters[0].name.text);
    const scope = new Scope(context.scope);
    scope.set(test.parameters[0].name.text, { kind: 'local', rust: `**${rust}`, type: entryType, isDeref: true });
    const passes = this.expression(test.body, { ...context, scope });
    if (passes.type !== 'bool') {
      skip(`filter of an enum list by a ${passes.type}`);
    }
    const reads = [...new Set([...list.reads, ...passes.reads])];
    const receiver = this.parenthesised(list, 9);
    const code = `${receiver}.iter().filter(|${rust}| ${passes.code}).copied().collect::<Vec<_>>()`;
    return value(code, `vec:${entryType}`, 9, reads);
  }

  enumListMap(list, argument, context) {
    const mapper = unwrap(argument);
    let named;
    if (ts.isIdentifier(mapper)) {
      named = context.scope.get(mapper.text);
    }
    const isFunctionName = named !== undefined && named.kind === 'fn';
    if (isFunctionName) {
      return this.enumListMapByName(list, named, context);
    }
    const isArrow = ts.isArrowFunction(mapper) && mapper.parameters.length >= 1 && mapper.parameters.length <= 2;
    const areNamed = isArrow && mapper.parameters.every((parameter) => ts.isIdentifier(parameter.name));
    if (!areNamed) {
      skip('map of an enum list without named parameters');
    }
    const entryType = listEntryType(list.type);
    const [entry, place] = mapper.parameters;
    const entryRust = localName(entry.name.text);
    const scope = new Scope(context.scope);
    scope.set(entry.name.text, { kind: 'local', rust: entryRust, type: entryType });
    let pattern = `&${entryRust}`;
    let iterator = `${this.parenthesised(list, 9)}.iter()`;
    if (place !== undefined) {
      const placeRust = localName(place.name.text);
      scope.set(place.name.text, { kind: 'local', rust: placeRust, type: 'usize', isPosition: true });
      pattern = `(${placeRust}, &${entryRust})`;
      iterator = `${iterator}.enumerate()`;
    }
    const returnType = { type: entryType, rust: rustType(entryType) };
    const bodyContext = { ...context, scope, mode: 'function', returns: [], isTop: true };
    let body = '';
    if (ts.isExpression(mapper.body)) {
      const item = this.expression(mapper.body, bodyContext);
      body = this.convert(item, entryType, 'the map');
    } else {
      const lines = this.block(mapper.body.statements, bodyContext, 1);
      const fixed = this.fixReturns(lines, bodyContext.returns, returnType);
      body = `{\n${fixed.join('\n')}\n}`;
    }
    const code = `${iterator}.map(|${pattern}| ${body}).collect::<Vec<_>>()`;
    return value(code, `vec:${entryType}`, 9, list.reads);
  }

  enumListMapByName(list, binding, context) {
    const entryType = listEntryType(list.type);
    const scope = new Scope(context.scope);
    scope.set('entry', { kind: 'local', rust: 'entry', type: entryType });
    const entryContext = { ...context, scope };
    const call = this.functionCall(binding, [ts.factory.createIdentifier('entry')], entryContext);
    const code = `${this.parenthesised(list, 9)}.iter().map(|&entry| ${call.code}).collect::<Vec<_>>()`;
    return value(code, `vec:${call.type}`, 9, list.reads);
  }

  textListFilter(list, argument, context) {
    const test = unwrap(argument);
    const isArrow = ts.isArrowFunction(test) && test.parameters.length === 1;
    if (!isArrow) {
      skip('filter of a list of texts without a one-parameter arrow');
    }
    const [parameter] = test.parameters;
    if (!ts.isIdentifier(parameter.name)) {
      skip('filter of a list of texts with a pattern');
    }
    if (!ts.isExpression(test.body)) {
      skip('filter of a list of texts with a block');
    }
    const rust = localName(parameter.name.text);
    const scope = new Scope(context.scope);
    scope.set(parameter.name.text, { kind: 'local', rust: `**${rust}`, type: 'String', isDeref: true });
    const passes = this.expression(test.body, { ...context, scope });
    if (passes.type !== 'bool') {
      skip(`filter of a list of texts by a ${passes.type}`);
    }
    const reads = [...new Set([...list.reads, ...passes.reads])];
    const receiver = this.parenthesised(list, 9);
    const code = `${receiver}.iter().filter(|${rust}| ${passes.code}).cloned().collect::<Vec<String>>()`;
    return value(code, 'vec:String', 9, reads);
  }

  methodCall(callee, args, context) {
    const method = callee.name.text;
    const target = unwrap(callee.expression);
    const isArrayFrom = ts.isIdentifier(target) && target.text === 'Array' && method === 'from';
    if (isArrayFrom) {
      skip('Array.from outside a module constant');
    }
    const pattern = textPatternBinding(target, context);
    const isPatternTest = pattern !== null && method === 'test';
    if (isPatternTest) {
      return this.textPatternCall(pattern, args, context);
    }
    const formatBinding = this.numberFormatBinding(target, context);
    const isFormat = formatBinding !== null && method === 'format';
    if (isFormat) {
      return this.numberFormatCall(formatBinding, args, context);
    }
    const object = this.expression(callee.expression, context);
    const isClickOrSubmit = object.type === MOUSE_EVENT || object.type === SUBMIT_EVENT || object.type === KEYBOARD_EVENT;
    const isPreventDefault = isClickOrSubmit && method === 'preventDefault' && args.length === 0;
    if (isPreventDefault) {
      return value(`${object.code}.prevent_default()`, 'unit', 9, object.reads);
    }
    const textTest = TEXT_TESTS[method];
    const isTextTest = textTest !== undefined && isText(object.type) && args.length === 1;
    if (isTextTest) {
      return this.textTest(object, textTest, args[0], context);
    }
    const isCase = method === 'toUpperCase' || method === 'toLowerCase';
    if (isCase && isText(object.type)) {
      const rustMethod = CASE_METHODS[method];
      return value(`${this.parenthesised(object, 9)}.${rustMethod}()`, 'String', 9, object.reads);
    }
    const isLocaleText = method === 'toLocaleString' && isNumber(object.type);
    if (isLocaleText) {
      return this.localeText(object, args);
    }
    const isTrim = method === 'trim' && isText(object.type) && args.length === 0;
    if (isTrim) {
      return value(`${this.parenthesised(object, 9)}.trim().to_string()`, 'String', 9, object.reads);
    }
    const isCharAt = method === 'charAt' && isText(object.type) && args.length === 1;
    if (isCharAt) {
      return this.charAt(object, args[0], context);
    }
    const isTextList = object.type === 'vec:String';
    const isOneArgument = args.length === 1;
    const isTextListIncludes = isTextList && method === 'includes' && isOneArgument;
    if (isTextListIncludes) {
      return this.textListIncludes(object, args[0], context);
    }
    const isTextListFilter = isTextList && method === 'filter' && isOneArgument;
    if (isTextListFilter) {
      return this.textListFilter(object, args[0], context);
    }
    const isList = object.type.startsWith('array:') || object.type.startsWith('vec:');
    const isFill = isList && method === 'map' && isOneArgument && isFillArrow(args[0]);
    if (isFill) {
      return this.listFill(object, args[0], context);
    }
    const isRows = object.type.startsWith('array:struct:');
    const isRowsFilter = isRows && method === 'filter' && isOneArgument;
    if (isRowsFilter) {
      return this.rowsFilter(object, args[0], context);
    }
    const isRowsFlatMap = isRows && method === 'flatMap' && isOneArgument;
    if (isRowsFlatMap) {
      return this.rowsFlatMap(object, args[0], context);
    }
    const isRowsMap = isRows && method === 'map' && isOneArgument;
    const isIndexMap = isRowsMap && isIndexOnlyArrow(args[0]);
    if (isIndexMap) {
      return this.rowIndexMap(object, args[0], context);
    }
    if (isRowsMap) {
      return this.rowTextsMap(object, args[0], context);
    }
    const isConstantCopyList = object.type.startsWith('array:') && isCopyType(object.type.slice('array:'.length));
    const isCopyList = isConstantCopyList || isEnumListType(object.type);
    const isEnumList = isEnumListType(object.type) || object.type.startsWith('array:enum:');
    const isEnumListFilter = isEnumList && method === 'filter' && isOneArgument;
    if (isEnumListFilter) {
      return this.enumListFilter(object, args[0], context);
    }
    const isEnumListMap = isEnumList && method === 'map' && isOneArgument;
    if (isEnumListMap) {
      return this.enumListMap(object, args[0], context);
    }
    const isValueSearch = method === 'includes' || method === 'indexOf';
    const isListValueSearch = isCopyList && isValueSearch && isOneArgument;
    if (isListValueSearch) {
      return this.listValueSearch(object, method, args[0], context);
    }
    const isSearchable = isRows || isCopyList;
    const isRowSearch = ROW_SEARCHES.has(method);
    const hasOneArgument = args.length === 1;
    const isRowTest = isSearchable && isRowSearch && hasOneArgument;
    if (isRowTest) {
      return this.rowTest(object, method, args[0], context);
    }
    const isListSlice = object.type.startsWith('array:') && method === 'slice';
    if (isListSlice) {
      return this.listSlice(object, args, context);
    }
    const isFixed = method === 'toFixed' && isNumber(object.type);
    if (isFixed) {
      return this.fixedText(object, args);
    }
    const isTexts = object.type === 'vec:str' || object.type === 'vec:String' || object.type === 'array:str';
    const isJoin = isTexts && method === 'join' && args.length === 1;
    if (isJoin) {
      const separator = this.expression(args[0], context);
      if (separator.type !== 'str') {
        skip(`join with a ${separator.type}`);
      }
      const reads = [...new Set([...object.reads, ...separator.reads])];
      return value(`${this.parenthesised(object, 9)}.join(${separator.code})`, 'String', 9, reads);
    }
    skip(`method ${method} on a ${object.type}`);
  }

  fixedText(object, args) {
    const [digits] = args;
    const isKnownDigits = args.length === 1 && ts.isNumericLiteral(unwrap(digits));
    const isKnownNumber = typeof object.number === 'number';
    const isKnown = isKnownDigits && isKnownNumber;
    if (!isKnown) {
      skip(`method toFixed on a ${object.type} the module does not know`);
    }
    const text = object.number.toFixed(Number(unwrap(digits).text));
    const fixed = value(rustString(text), 'str', 9, []);
    fixed.literal = text;
    return fixed;
  }

  rowTest(object, method, argument, context) {
    const isRows = object.type.startsWith('array:struct:');
    if (!isRows) {
      return this.listTest(object, method, argument, context);
    }
    const arrow = unwrap(argument);
    const isArrow = ts.isArrowFunction(arrow);
    const hasOneParameter = isArrow && arrow.parameters.length === 1;
    const isNamedParameter = hasOneParameter && ts.isIdentifier(arrow.parameters[0].name);
    if (!isNamedParameter) {
      skip(`${method} with another function than one taking a row`);
    }
    if (ts.isBlock(arrow.body)) {
      skip(`${method} with a function body`);
    }
    const struct = object.type.slice('array:struct:'.length);
    const name = arrow.parameters[0].name.text;
    const rust = localName(name);
    const scope = new Scope(context.scope);
    scope.set(name, { kind: 'item', rust, struct });
    const test = this.expression(arrow.body, { ...context, scope });
    if (test.type !== 'bool') {
      skip(`${method} with a test giving ${test.type}`);
    }
    const reads = readsOf(object, test);
    const iterator = `${this.parenthesised(object, 9)}.iter()`;
    if (method === 'some') {
      return value(`${iterator}.any(|${rust}| ${test.code})`, 'bool', 9, reads);
    }
    if (method === 'findIndex') {
      return positionOf(iterator, `|${rust}| ${test.code}`, reads);
    }
    const found = value(`${iterator}.find(|${rust}| ${test.code})`, `option:struct:${struct}`, 9, reads);
    found.isRef = true;
    return found;
  }

  rowsFilter(object, argument, context) {
    const arrow = unwrap(argument);
    const isArrow = ts.isArrowFunction(arrow) && arrow.parameters.length === 1;
    const isNamed = isArrow && ts.isIdentifier(arrow.parameters[0].name);
    if (!isNamed) {
      skip('filter of rows without a one-parameter arrow');
    }
    if (ts.isBlock(arrow.body)) {
      skip('filter of rows with a function body');
    }
    const struct = object.type.slice('array:struct:'.length);
    const name = arrow.parameters[0].name.text;
    const rust = localName(name);
    const scope = new Scope(context.scope);
    scope.set(name, { kind: 'item', rust, struct });
    const test = this.expression(arrow.body, { ...context, scope });
    if (test.type !== 'bool') {
      skip(`filter with a test giving ${test.type}`);
    }
    const reads = readsOf(object, test);
    const code = `${this.parenthesised(object, 9)}.iter().filter(|${rust}| ${test.code})`;
    return value(code, `passing:struct:${struct}`, 9, reads);
  }

  listTest(object, method, argument, context) {
    const arrow = unwrap(argument);
    const isArrow = ts.isArrowFunction(arrow);
    const hasOneParameter = isArrow && arrow.parameters.length === 1;
    const isNamedParameter = hasOneParameter && ts.isIdentifier(arrow.parameters[0].name);
    if (!isNamedParameter) {
      skip(`${method} with another function than one taking a value`);
    }
    if (ts.isBlock(arrow.body)) {
      skip(`${method} with a function body`);
    }
    const elementType = object.type.slice('array:'.length);
    const name = arrow.parameters[0].name.text;
    const searched = searchedValueOf(arrow.body, name);
    const isMembership = method === 'some' && searched !== null;
    if (isMembership) {
      return this.listContains(object, searched, elementType, context);
    }
    const rust = localName(name);
    const scope = new Scope(context.scope);
    scope.set(name, { kind: 'local', rust, type: elementType });
    const test = this.expression(arrow.body, { ...context, scope });
    if (test.type !== 'bool') {
      skip(`${method} with a test giving ${test.type}`);
    }
    const reads = readsOf(object, test);
    const iterator = `${this.parenthesised(object, 9)}.iter()`;
    const closure = `|&${rust}| ${test.code}`;
    if (method === 'some') {
      return value(`${iterator}.any(${closure})`, 'bool', 9, reads);
    }
    if (method === 'findIndex') {
      return positionOf(iterator, closure, reads);
    }
    return value(`${iterator}.copied().find(${closure})`, `option:${elementType}`, 9, reads);
  }

  rowsFlatMap(object, argument, context) {
    const arrow = unwrap(argument);
    const isArrow = ts.isArrowFunction(arrow) && arrow.parameters.length === 1;
    const isNamed = isArrow && ts.isIdentifier(arrow.parameters[0].name);
    if (!isNamed) {
      skip('flatMap of rows without a one-parameter arrow');
    }
    if (ts.isBlock(arrow.body)) {
      skip('flatMap of rows with a function body');
    }
    const struct = object.type.slice('array:struct:'.length);
    const name = arrow.parameters[0].name.text;
    const rust = localName(name);
    const scope = new Scope(context.scope);
    scope.set(name, { kind: 'item', rust, struct });
    const held = this.expression(arrow.body, { ...context, scope });
    const entryType = listEntryType(held.type);
    const isCopyList = held.type.startsWith('array:') && isCopyType(entryType);
    if (!isCopyList) {
      skip(`flatMap of rows into a ${held.type}`);
    }
    const entries = `${this.parenthesised(held, 9)}.iter().copied()`;
    const flattened = `${this.parenthesised(object, 9)}.iter().flat_map(|${rust}| ${entries})`;
    const code = `${flattened}.collect::<Vec<${rustType(entryType)}>>()`;
    return value(code, `vec:${entryType}`, 9, readsOf(object, held));
  }

  listSlice(object, args, context) {
    const [start, end] = args;
    const startsAtZero = start !== undefined && start.kind === K.NumericLiteral && start.text === '0';
    const isTaken = startsAtZero && end !== undefined && args.length === 2;
    if (!isTaken) {
      skip('slice of a list from another place than its start');
    }
    const isNamed = /^[A-Za-z_][A-Za-z0-9_]*$/.test(object.code);
    if (!isNamed) {
      skip('slice of a list worked out in place');
    }
    const count = this.expression(end, context);
    const countCode = this.convert(count, 'usize', 'a slice end');
    const length = `${object.code}.len()`;
    const code = `&${object.code}[..${this.parenthesised(value(countCode, 'usize', 9), 9)}.min(${length})]`;
    const sliced = value(code, object.type, 9, readsOf(object, count));
    sliced.isRef = true;
    return sliced;
  }

  listValueSearch(object, method, argument, context) {
    const elementType = listEntryType(object.type);
    if (method === 'includes') {
      return this.listContains(object, argument, elementType, context);
    }
    const searched = this.expression(argument, context);
    const candidate = value('candidate', elementType, 9);
    let compared = candidate.code;
    const isSameType = searched.type === elementType;
    const isCountForNumber = elementType === 'usize' && searched.type === 'i32';
    if (isCountForNumber) {
      compared = this.convert(candidate, 'i32', 'indexOf');
    }
    const isComparable = isSameType || isCountForNumber;
    if (!isComparable) {
      skip(`indexOf comparing a ${elementType} with a ${searched.type}`);
    }
    const reads = readsOf(object, searched);
    const iterator = `${this.parenthesised(object, 9)}.iter()`;
    const closure = `|&candidate| ${compared} == ${this.parenthesised(searched, 9)}`;
    return positionOf(iterator, closure, reads);
  }

  listContains(object, searchedNode, elementType, context) {
    const searched = this.expression(searchedNode, context);
    const isSameType = searched.type === elementType;
    const isOwnedText = searched.type === 'String' && elementType === 'str';
    if (!isSameType && !isOwnedText) {
      skip(`some comparing a ${elementType} with a ${searched.type}`);
    }
    let argument = `&${this.parenthesised(searched, 9)}`;
    if (isOwnedText) {
      argument = `&${this.parenthesised(searched, 9)}.as_str()`;
    }
    const reads = readsOf(object, searched);
    return value(`${this.parenthesised(object, 9)}.contains(${argument})`, 'bool', 9, reads);
  }

  charAt(object, argument, context) {
    const index = this.expression(argument, context);
    const isWholeIndex = isWholeLiteral(index);
    if (!isWholeIndex) {
      skip('charAt at an index that is not a whole number');
    }
    let pick = `nth(${index.code})`;
    const isFirst = index.code === '0';
    if (isFirst) {
      pick = 'next()';
    }
    const code = `${this.parenthesised(object, 9)}.chars().${pick}.map(String::from).unwrap_or_default()`;
    return value(code, 'String', 9, object.reads);
  }

  textTest(object, rustMethod, argument, context) {
    const item = this.expression(argument, context);
    if (!isText(item.type)) {
      skip(`${rustMethod} given a ${item.type}`);
    }
    let pattern = item.code;
    const isOwned = item.type === 'String';
    if (isOwned) {
      pattern = `&${this.parenthesised(item, 9)}`;
    }
    const code = `${this.parenthesised(object, 9)}.${rustMethod}(${pattern})`;
    const reads = [...new Set([...object.reads, ...item.reads])];
    return value(code, 'bool', 9, reads);
  }

  enumRecordOf(node, context) {
    const target = unwrap(node);
    if (!ts.isIdentifier(target)) {
      return null;
    }
    const binding = context.scope.get(target.text);
    const isRecord = binding !== undefined && binding.kind === 'enum-record';
    if (!isRecord) {
      return null;
    }
    return binding;
  }

  enumRecordEntry(record, indexNode, context) {
    const key = this.expression(indexNode, context);
    const isKey = key.type === `enum:${record.enum}`;
    if (!isKey) {
      skip(`${record.enum} record read by a ${key.type}`);
    }
    return value(`${this.parenthesised(key, 9)}.${record.method}()`, `struct:${record.struct}`, 9, key.reads);
  }

  textPatternOf(node, name, isExported) {
    if (!ts.isRegularExpressionLiteral(node)) {
      return null;
    }
    const rust = TEXT_PATTERNS[node.text];
    if (rust === undefined) {
      skip(`module constant ${name}: the pattern ${node.text}`);
    }
    if (isExported) {
      skip(`exports the pattern ${name}`);
    }
    return { kind: 'text-pattern', name, rust };
  }

  textPatternCall(pattern, args, context) {
    const isOneText = args.length === 1;
    if (!isOneText) {
      skip(`${pattern.name}.test with ${args.length} arguments`);
    }
    const text = this.expression(args[0], context);
    if (!isText(text.type)) {
      skip(`${pattern.name}.test of a ${text.type}`);
    }
    this.useCrate(`text_pattern::${pattern.rust}`);
    let argument = text.code;
    const isOwned = text.type === 'String';
    if (isOwned) {
      argument = `&${this.parenthesised(text, 9)}`;
    }
    return value(`${pattern.rust}(${argument})`, 'bool', 9, text.reads);
  }

  numberFormatBinding(target, context) {
    if (!ts.isIdentifier(target)) {
      return null;
    }
    const binding = context.scope.get(target.text);
    const isFormat = binding !== undefined && binding.kind === 'number-format';
    if (!isFormat) {
      return null;
    }
    return binding;
  }

  localeText(object, args) {
    const [localeNode] = args;
    const hasOneText = args.length === 1 && ts.isStringLiteral(localeNode);
    if (!hasOneText) {
      skip('toLocaleString without one locale');
    }
    const variant = NUMBER_LOCALES[localeNode.text];
    if (variant === undefined) {
      skip(`toLocaleString in the locale ${localeNode.text}`);
    }
    this.useCrate('number_format::NumberFormat');
    this.useCrate('number_format::NumberFormatOptions');
    this.useCrate('number_format::NumberLocale');
    this.addHelper('locale_text', LOCALE_TEXT_HELPER);
    const float = this.floatLiteral(object);
    const code = `locale_text(${float.code}, NumberLocale::${variant})`;
    return value(code, 'String', 9, object.reads);
  }

  addHelper(name, code) {
    const isAdded = this.helperNames.has(name);
    if (isAdded) {
      return;
    }
    this.helperNames.add(name);
    this.helpers.push(code);
  }

  styleObject(node, context) {
    const pieces = [];
    const reads = [];
    let isFirst = true;
    for (const property of node.properties) {
      if (!ts.isPropertyAssignment(property)) {
        skip(`style with ${kindName(property)}`);
      }
      const key = property.name.text;
      if (key === undefined) {
        skip('style with a computed key');
      }
      const cssName = cssProperty(key);
      const item = this.expression(property.initializer, context);
      reads.push(...item.reads);
      let separator = ';';
      if (isFirst) {
        separator = '';
      }
      isFirst = false;
      if (item.type === 'str') {
        const literal = /^"(.*)"$/.exec(item.code);
        const isReadText = literal === null;
        if (isReadText) {
          pieces.push({ text: `${separator}${cssName}:` });
          pieces.push({ code: item.code });
          continue;
        }
        pieces.push({ text: `${separator}${cssName}:${literal[1]}` });
        continue;
      }
      if (item.type === 'String') {
        pieces.push({ text: `${separator}${cssName}:` });
        pieces.push({ code: item.code, isFormat: item.code.startsWith('format!(') });
        continue;
      }
      if (isNumber(item.type)) {
        let unit = '';
        if (takesPixels(key)) {
          unit = 'px';
        }
        pieces.push({ text: `${separator}${cssName}:` });
        pieces.push({ code: item.code });
        pieces.push({ text: unit });
        continue;
      }
      skip(`style value of type ${item.type}`);
    }
    return this.styleText(pieces, readsOf({ reads }));
  }

  styleText(pieces, reads) {
    let format = '';
    const args = [];
    for (const piece of pieces) {
      if (piece.text !== undefined) {
        format += piece.text.replaceAll('{', '{{').replaceAll('}', '}}');
        continue;
      }
      const inlined = /^format!\("([^"]*)"\)$/.exec(piece.code);
      if (inlined !== null) {
        format += inlined[1];
        continue;
      }
      let parts = null;
      if (piece.isFormat) {
        parts = formatParts(piece.code);
      }
      if (parts !== null) {
        format += parts.format;
        args.push(...parts.args);
        continue;
      }
      const isName = /^[a-z_][a-z0-9_]*$/.test(piece.code);
      if (isName) {
        format += `{${piece.code}}`;
        continue;
      }
      format += '{}';
      args.push(piece.code);
    }
    const hasArgs = /\{[^{}]*\}/.test(format.replaceAll('{{', '').replaceAll('}}', ''));
    if (!hasArgs) {
      const plain = format.replaceAll('{{', '{').replaceAll('}}', '}');
      return value(rustString(plain), 'str', 9, reads);
    }
    const argText = argumentsText(args);
    return value(`format!("${format}"${argText})`, 'style', 9, reads);
  }

  componentRow(node) {
    const props = {};
    let takesChildren = false;
    for (const prop of this.propsOf(node)) {
      if (prop.isChildren) {
        takesChildren = true;
        continue;
      }
      if (prop.isSlot) {
        props[prop.name] = { kind: 'view', rust: prop.rust, required: false };
        continue;
      }
      if (prop.isClass) {
        props[prop.name] = { kind: 'string', rust: 'class' };
        continue;
      }
      const isTextList = prop.type === 'array:str';
      if (isTextList) {
        props[prop.name] = { kind: 'text-slice', rust: prop.rust, type: prop.type, required: true };
        continue;
      }
      const isCountList = prop.type === 'array:usize';
      if (isCountList) {
        props[prop.name] = { kind: 'count-slice', rust: prop.rust, type: prop.type, required: true };
        continue;
      }
      if (prop.isCallback) {
        let valueType;
        if (prop.param !== null) {
          valueType = prop.param.type;
        }
        props[prop.name] = { kind: 'event', leptos: prop.rust, dioxus: prop.rust, event: 'value', value: valueType };
        continue;
      }
      const isReactive = prop.isReactive === true;
      const isRequired = prop.isOptional !== true;
      let passedType = prop.type;
      if (prop.passedType !== undefined) {
        passedType = prop.passedType;
      }
      const row = { kind: 'value', rust: prop.rust, type: passedType, required: isRequired, isReactive };
      const isWhole = passedType === 'i32' || passedType === 'option:i32';
      if (isWhole) {
        row.floatKey = this.floatPropKey(node, prop.name);
      }
      props[prop.name] = row;
    }
    const attributes = { leptos: 'none', dioxus: 'none' };
    return { kind: 'component', rust: node.name.text, props, attributes, children: takesChildren };
  }

  propsOf(node) {
    const props = [];
    if (node.parameters.length === 0) {
      return props;
    }
    const [parameter] = node.parameters;
    const isPattern = node.parameters.length === 1 && ts.isObjectBindingPattern(parameter.name);
    if (!isPattern) {
      skip('the component takes props without a pattern');
    }
    const members = this.propMembers(parameter.type);
    for (const element of parameter.name.elements) {
      const hasRename = element.propertyName !== undefined;
      const isSpread = element.dotDotDotToken !== undefined;
      const isPlain = !hasRename && !isSpread;
      if (!isPlain) {
        skip('a prop with a rename or a default');
      }
      const defaultNode = element.initializer;
      const hasDefault = defaultNode !== undefined;
      const name = element.name.text;
      if (name === 'className') {
        props.push({ name, isClass: true });
        continue;
      }
      const member = members.get(name);
      if (member === undefined) {
        skip(`the component takes the prop ${name}`);
      }
      const isChildren = name === 'children' && isReactNode(member.type);
      if (isChildren) {
        props.push({ name, isChildren: true });
        continue;
      }
      const isView = isReactNode(member.type);
      const isLeftOut = member.questionToken !== undefined;
      const isSlot = isView && isLeftOut && !hasDefault;
      if (isSlot) {
        props.push({ name, isSlot: true, rust: localName(name) });
        continue;
      }
      const isOptional = member.questionToken !== undefined || hasDefault;
      if (isOptional) {
        props.push(this.optionalProp(node, name, member, defaultNode));
        continue;
      }
      const callback = this.callbackProp(member.type, name, `${node.name.text}.${name}`);
      if (callback !== null) {
        props.push(callback);
        continue;
      }
      const isCountList = isNumberListType(member.type);
      if (isCountList) {
        props.push({ name, isClass: false, rust: localName(name), type: 'array:usize', spelled: "&'static [usize]" });
        continue;
      }
      let typed = this.propTypeOf(member.type, name);
      const isEnumList = typed.type.startsWith('array:enum:');
      const isOwnedList = isEnumList && this.ownedTextProps.has(`${node.name.text}.${name}`);
      if (isOwnedList) {
        typed = { type: ownedType(typed.type), rust: rustType(ownedType(typed.type)) };
      }
      const isFloat = typed.type === 'i32' && this.floatParamKeys.has(this.floatPropKey(node, name));
      if (isFloat) {
        typed = { type: 'f64', rust: 'f64' };
      }
      let type = typed.type;
      const isText = type === 'str';
      let spelled = typed.rust;
      if (isText) {
        spelled = rustType(type);
      }
      const isOwnedText = isText && this.ownedTextProps.has(`${node.name.text}.${name}`);
      if (isOwnedText) {
        type = 'String';
        spelled = 'String';
      }
      const isReactive = this.isLeptos && this.reactiveProps.has(`${node.name.text}.${name}`);
      if (isReactive) {
        spelled = `Signal<${spelled}>`;
      }
      props.push({ name, isClass: false, rust: localName(name), type, spelled, isReactive });
    }
    return props;
  }

  optionalProp(node, name, member, defaultNode) {
    let typed = this.typeOf(member.type, `the prop ${name}`);
    const isFloat = typed.type === 'i32' && this.floatParamKeys.has(this.floatPropKey(node, name));
    if (isFloat) {
      typed = { type: 'f64', rust: 'f64' };
    }
    const isScalar = OPTIONAL_PROP_TYPES.has(typed.type) || typed.type.startsWith('enum:');
    if (!isScalar) {
      skip(`the component takes the optional prop ${name}`);
    }
    const isReactive = this.isLeptos && this.reactiveProps.has(`${node.name.text}.${name}`);
    if (isReactive) {
      skip(`the optional prop ${name} changes`);
    }
    let spelled = typed.rust;
    const isText = typed.type === 'str';
    if (isText) {
      spelled = rustType('str');
    }
    const rust = localName(name);
    const prop = { name, isClass: false, rust, isReactive: false, isOptional: true, passedType: typed.type };
    if (defaultNode === undefined) {
      const type = `option:${typed.type}`;
      return { ...prop, type, spelled: `Option<${spelled}>` };
    }
    const defaultCode = this.propDefault(typed, defaultNode, name);
    return { ...prop, type: typed.type, spelled, defaultCode };
  }

  propDefault(typed, node, name) {
    const inner = unwrap(node);
    const isEnum = typed.type.startsWith('enum:');
    if (isEnum) {
      return this.enumValue(typed.type, inner, `the default of ${name}`);
    }
    const isText = typed.type === 'str' && isTextLiteral(inner);
    if (isText) {
      return rustString(inner.text);
    }
    const isTrue = inner.kind === K.TrueKeyword;
    const isFalse = inner.kind === K.FalseKeyword;
    const isFlag = typed.type === 'bool' && (isTrue || isFalse);
    if (isFlag) {
      return String(isTrue);
    }
    const isWhole = typed.type === 'i32' && ts.isNumericLiteral(inner) && /^\d+$/.test(inner.text);
    if (isWhole) {
      return inner.text;
    }
    skip(`the default of ${name} is not a literal of its type`);
  }

  propMembers(typeNode) {
    const members = new Map();
    if (typeNode === undefined) {
      return members;
    }
    let literal = typeNode;
    const isNamed = ts.isTypeReferenceNode(typeNode) && ts.isIdentifier(typeNode.typeName);
    if (isNamed) {
      const binding = this.scope.get(typeNode.typeName.text);
      const isObjectType = binding !== undefined && binding.kind === 'object-type';
      if (!isObjectType) {
        return members;
      }
      literal = binding.literal;
    }
    if (!ts.isTypeLiteralNode(literal)) {
      return members;
    }
    for (const member of literal.members) {
      const isProperty = ts.isPropertySignature(member) && member.name !== undefined && ts.isIdentifier(member.name);
      if (isProperty) {
        members.set(member.name.text, member);
      }
    }
    return members;
  }

  componentProps(node, scope) {
    const props = [];
    for (const prop of this.propsOf(node)) {
      if (prop.isChildren) {
        const binding = { kind: 'children-prop', rust: 'children' };
        scope.set(prop.name, binding);
        props.push({ name: prop.name, binding, isChildren: true });
        continue;
      }
      if (prop.isSlot) {
        const binding = { kind: 'slot-prop', rust: prop.rust };
        scope.set(prop.name, binding);
        props.push({ name: prop.name, binding, isSlot: true, rust: prop.rust });
        continue;
      }
      if (prop.isClass) {
        const binding = { kind: 'class-prop', rust: 'caller_classes', used: false };
        scope.set(prop.name, binding);
        props.push({ name: prop.name, binding, isClass: true });
        continue;
      }
      if (prop.isCallback) {
        const binding = { kind: 'callback-prop', rust: prop.rust, type: prop.type, param: prop.param, component: node.name.text, name: prop.name };
        scope.set(prop.name, binding);
        props.push({ name: prop.name, binding, isClass: false, rust: prop.rust, spelled: prop.spelled, isCallback: true });
        continue;
      }
      let binding = { kind: 'local', rust: prop.rust, type: prop.type };
      const isWhole = prop.type === 'i32' || prop.type === 'option:i32';
      if (isWhole) {
        binding.floatKey = this.floatPropKey(node, prop.name);
      }
      const isBorrowedRow = prop.type.startsWith('struct:') && String(prop.spelled).startsWith('&');
      if (isBorrowedRow) {
        binding.isRef = true;
      }
      if (prop.isReactive) {
        binding = { kind: 'state', rust: prop.rust, type: prop.type, isSet: false, spelled: null, signalType: 'Signal' };
      }
      scope.set(prop.name, binding);
      const optional = { isOptional: prop.isOptional, defaultCode: prop.defaultCode };
      props.push({ name: prop.name, binding, isClass: false, rust: prop.rust, spelled: prop.spelled, ...optional });
    }
    return props;
  }

  markVariantFunctions(node) {
    const callees = new Map();
    const choices = [];
    const visit = (child) => {
      const isNamedDeclaration = ts.isVariableDeclaration(child) && ts.isIdentifier(child.name);
      if (isNamedDeclaration) {
        const callee = calleeNameOf(child.initializer);
        if (callee !== null) {
          callees.set(child.name.text, callee);
        }
      }
      const isAttribute = ts.isJsxAttribute(child) && child.initializer !== undefined;
      if (isAttribute) {
        choices.push(child);
      }
      ts.forEachChild(child, visit);
    };
    visit(node.body);
    for (const attribute of choices) {
      this.markVariantFunction(attribute, callees);
    }
  }

  markVariantFunction(attribute, callees) {
    const element = attribute.parent.parent;
    const tag = element.tagName;
    if (!ts.isIdentifier(tag)) {
      return;
    }
    const part = this.scope.get(tag.text);
    const prop = part?.props?.[attribute.name.getText(this.source)];
    const isEnumProp = prop !== undefined && prop.kind === 'enum';
    const isExpression = ts.isJsxExpression(attribute.initializer);
    if (!isEnumProp || !isExpression) {
      return;
    }
    const expression = unwrap(attribute.initializer.expression);
    let callee = calleeNameOf(expression);
    if (ts.isIdentifier(expression)) {
      callee = callees.get(expression.text) ?? null;
    }
    if (callee === null) {
      return;
    }
    const chooser = this.scope.get(callee);
    const isFunction = chooser !== undefined && chooser.kind === 'fn';
    const isWaiting = isFunction && !chooser.translated;
    if (!isWaiting) {
      return;
    }
    const texts = returnedTextsOf(chooser.node);
    const fitsProp = texts !== null && texts.every((text) => prop.values[text] !== undefined);
    if (fitsProp) {
      chooser.returnEnum = { part, prop };
    }
  }

  translateComponent(node) {
    const name = node.name?.text;
    if (name === undefined) {
      skip('anonymous default export');
    }
    const scope = new Scope(this.scope);
    const props = this.componentProps(node, scope);
    this.markVariantFunctions(node);
    const frame = new Frame();
    const context = { scope, mode: 'render', frame, returns: undefined, componentScope: scope };
    const statements = node.body.statements;
    const states = [];
    const handlers = [];
    const effects = [];
    const branches = [];
    let returned = null;
    for (let index = 0; index < statements.length; index++) {
      const statement = statements[index];
      const isLast = index === statements.length - 1;
      if (ts.isIfStatement(statement)) {
        branches.push(this.earlyReturn(statement, context));
        continue;
      }
      if (ts.isReturnStatement(statement)) {
        if (!isLast) {
          skip('early return in the component');
        }
        returned = statement.expression;
        continue;
      }
      if (ts.isFunctionDeclaration(statement)) {
        handlers.push(this.declareHandler(statement, scope));
        continue;
      }
      const choice = letChoiceOf(statements, index);
      if (choice !== null) {
        this.componentVariables(choice.statement, context, states);
        index += choice.ifCount;
        continue;
      }
      if (ts.isVariableStatement(statement)) {
        this.componentVariables(statement, context, states);
        continue;
      }
      const effect = this.effectCall(statement, scope);
      if (effect !== null) {
        effects.push(effect);
        continue;
      }
      const isKeptHeight = this.keptHeight(statement, context);
      if (isKeptHeight) {
        continue;
      }
      skip(`component statement ${kindName(statement)}`);
    }
    if (returned === null || returned === undefined) {
      skip('the component returns nothing');
    }
    if (!isJsx(returned)) {
      skip('the component returns something else than JSX');
    }
    this.markHandlerUses(node.body, scope);
    const handlerLines = this.handlerLines(handlers, context);
    const effectLines = [];
    for (const effect of effects) {
      effectLines.push(...this.effect(effect, context));
    }
    const view = this.jsxRoot(returned, context);
    const isDefault = node === this.component;
    const isLocal = !isDefault && !this.isExported(node);
    return { name, states, handlerLines, effectLines, frame, view, props, isDefault, isLocal, branches };
  }

  earlyReturn(statement, context) {
    if (statement.elseStatement !== undefined) {
      skip('component if with an else');
    }
    const body = statementsOf(statement.thenStatement);
    const [only] = body;
    const isOneReturn = body.length === 1 && ts.isReturnStatement(only);
    if (!isOneReturn) {
      skip('component if that does more than return');
    }
    const returned = only.expression;
    const drawsJsx = returned !== undefined && isJsx(returned);
    if (!drawsJsx) {
      skip('component if returning something else than JSX');
    }
    const test = this.expression(statement.expression, context);
    if (test.type !== 'bool') {
      skip(`component if on a ${test.type}`);
    }
    const followsState = test.reads.length > 0;
    const view = this.jsxRoot(returned, context);
    return { test, view, followsState };
  }

  componentVariables(statement, context, states) {
    const isConst = (statement.declarationList.flags & ts.NodeFlags.Const) !== 0;
    if (!isConst) {
      skip('let variable in the component');
    }
    for (const declaration of statement.declarationList.declarations) {
      const initializer = unwrap(declaration.initializer);
      const isHookCall = ts.isCallExpression(initializer) && ts.isIdentifier(initializer.expression);
      if (isHookCall) {
        const binding = context.scope.get(initializer.expression.text);
        const isHook = binding !== undefined && binding.kind === 'hook';
        if (isHook) {
          this.hook(binding.name, declaration, initializer, context, states);
          continue;
        }
        const isStructHook = binding !== undefined && binding.kind === 'struct-hook';
        if (isStructHook) {
          this.structHook(binding, declaration, initializer, context);
          continue;
        }
        const isAutoplay = binding !== undefined && binding.kind === 'autoplay-hook';
        if (isAutoplay) {
          this.autoplay(binding, declaration, initializer, context);
          continue;
        }
        const isSession = binding !== undefined && binding.kind === 'session-hook';
        if (isSession) {
          this.session(binding, declaration, initializer, context);
          continue;
        }
        const isTimeouts = binding !== undefined && binding.kind === 'timeouts-hook';
        if (isTimeouts) {
          this.timeouts(binding, declaration, context);
          continue;
        }
        const isPress = binding !== undefined && binding.kind === 'press-hook';
        if (isPress) {
          this.press(binding, declaration, initializer, context);
          continue;
        }
      }
      const isStateFields = ts.isObjectBindingPattern(declaration.name) && this.isSessionState(initializer, context);
      if (isStateFields) {
        this.sessionStateFields(declaration.name, initializer, context);
        continue;
      }
      const isConstantFields = ts.isObjectBindingPattern(declaration.name) && ts.isIdentifier(initializer);
      if (isConstantFields) {
        this.constantFields(declaration.name, initializer, context);
        continue;
      }
      if (!ts.isIdentifier(declaration.name)) {
        skip('component constant with a pattern');
      }
      const isSteps = isAutoplayStepList(initializer);
      if (isSteps) {
        context.scope.set(declaration.name.text, { kind: 'autoplay-steps', node: initializer });
        continue;
      }
      this.derived(declaration, context);
    }
  }

  hook(hookName, declaration, call, context, states) {
    if (hookName === 'useId') {
      if (!ts.isIdentifier(declaration.name)) {
        skip('useId into a pattern');
      }
      this.useCrate('use_id');
      const rust = localName(declaration.name.text);
      context.scope.set(declaration.name.text, { kind: 'local', rust, type: 'String', isId: true });
      context.frame.taken.add(rust);
      context.frame.lines.push(`let ${rust} = use_id();`);
      return;
    }
    if (hookName === 'useState') {
      this.state(declaration, call, context, states);
      return;
    }
    if (hookName === 'usePrefersReducedMotion') {
      this.reducedMotion(declaration, context);
      return;
    }
    if (hookName === 'useRef') {
      this.focusRef(declaration, call, context);
      return;
    }
    skip(`hook ${hookName}`);
  }

  constantFields(pattern, initializer, context) {
    const object = this.expression(initializer, context);
    const isStruct = object.type.startsWith('struct:');
    const isFixed = object.reads.length === 0;
    if (!isStruct) {
      skip(`component constant with a pattern on a ${object.type}`);
    }
    for (const element of pattern.elements) {
      const hasRename = element.propertyName !== undefined;
      const isName = ts.isIdentifier(element.name);
      const hasDefault = element.initializer !== undefined;
      const isPlain = isName && !hasRename && !hasDefault;
      if (!isPlain) {
        skip('component constant with a renamed or nested field');
      }
      const name = element.name.text;
      const field = this.structField(object, name);
      if (isFixed) {
        context.scope.set(name, { kind: 'const', rust: field.code, type: field.type, isRef: field.isRef === true });
        continue;
      }
      this.derivedField(name, field, element, context);
    }
  }

  autoplay(binding, declaration, call, context) {
    const pattern = declaration.name;
    if (!ts.isObjectBindingPattern(pattern)) {
      skip('useAutoplay into something else than an object pattern');
    }
    const [stepsArgument, optionsArgument] = call.arguments;
    const stepsNode = this.autoplayStepsNode(stepsArgument, context);
    const handsHandlers = namesHandler(stepsNode, context.scope) || namesHandler(optionsArgument, context.scope);
    const steps = this.autoplaySteps(stepsNode, context);
    const options = this.autoplayOptions(optionsArgument, context);
    const local = context.frame.name('autoplay');
    const body = declaration.parent.parent.parent;
    let generics = '';
    if (this.isLeptos) {
      const tag = this.autoplayTag(body, pattern, context);
      generics = `::<leptos::html::${pascal(tag)}>`;
    }
    this.useItem(binding.row.path, 'use_autoplay');
    this.useItem(binding.row.path, 'AutoplayStep');
    this.useItem(binding.row.path, 'AutoplayOptions');
    if (handsHandlers) {
      context.frame.handlerMark ??= context.frame.lines.length;
    }
    context.frame.lines.push(`let ${local} = use_autoplay${generics}(${steps}, ${options});`);
    for (const element of pattern.elements) {
      const hasRename = element.propertyName !== undefined;
      const isName = ts.isIdentifier(element.name);
      const isPlain = isName && !hasRename;
      if (!isPlain) {
        skip('useAutoplay field renamed or nested');
      }
      const name = element.name.text;
      if (name === 'ref') {
        context.scope.set(name, { kind: 'autoplay-ref', autoplay: local, kept: null });
        continue;
      }
      if (name === 'restart') {
        const restart = context.frame.name('restart');
        if (this.isLeptos) {
          context.frame.lines.push(`let ${restart} = move || ${local}.restart.run(());`);
        } else {
          context.frame.lines.push(`let ${restart} = move || ${local}.restart();`);
        }
        context.scope.set(name, { kind: 'hook-method', rust: restart, params: [] });
        continue;
      }
      const field = AUTOPLAY_SIGNALS[name];
      if (field === undefined) {
        skip(`useAutoplay field ${name}`);
      }
      const rust = context.frame.name(localName(name));
      if (this.isLeptos) {
        context.frame.lines.push(`let ${rust} = ${local}.${field};`);
      } else {
        context.frame.lines.push(`let ${rust} = use_memo(move || ${local}.${field}());`);
      }
      let signalType = 'Memo';
      if (this.isLeptos) {
        signalType = 'Signal';
      }
      context.scope.set(name, { kind: 'state', rust, type: 'bool', isSet: false, spelled: null, isHookSignal: true, signalType });
    }
  }

  session(binding, declaration, call, context) {
    const pattern = declaration.name;
    if (!ts.isObjectBindingPattern(pattern)) {
      skip('useSession into something else than an object pattern');
    }
    const hasOne = call.arguments.length === 1;
    if (!hasOne) {
      skip(`useSession with ${call.arguments.length} arguments`);
    }
    const config = this.sessionConfig(call.arguments[0], context);
    const local = context.frame.name('session');
    const body = declaration.parent.parent.parent;
    let generics = '';
    if (this.isLeptos) {
      const tag = this.autoplayTag(body, pattern, context);
      generics = `::<leptos::html::${pascal(tag)}, _, _>`;
    }
    this.useItem(binding.row.path, 'use_session');
    this.useItem(binding.row.path, 'SessionConfig');
    context.frame.lines.push(`let ${local} = use_session${generics}(${config.code});`);
    let signalType = 'Memo';
    if (this.isLeptos) {
      signalType = 'Signal';
    }
    for (const element of pattern.elements) {
      const hasRename = element.propertyName !== undefined;
      const isPlain = ts.isIdentifier(element.name) && !hasRename;
      if (!isPlain) {
        skip('useSession field renamed or nested');
      }
      const name = element.name.text;
      if (name === 'ref') {
        context.scope.set(name, { kind: 'autoplay-ref', autoplay: local, kept: null });
        continue;
      }
      if (name === 'restart') {
        const restart = context.frame.name('restart');
        if (this.isLeptos) {
          context.frame.lines.push(`let ${restart} = move || ${local}.restart.run(());`);
        } else {
          context.frame.lines.push(`let ${restart} = move || ${local}.restart();`);
        }
        context.scope.set(name, { kind: 'hook-method', rust: restart, params: [] });
        continue;
      }
      if (name === 'act') {
        const act = context.frame.name('act');
        if (this.isLeptos) {
          context.frame.lines.push(`let ${act} = ${local}.act;`);
        }
        context.scope.set(name, { kind: 'session-act', rust: act, session: local, action: config.action });
        continue;
      }
      const field = SESSION_FLAGS.get(name);
      let type = 'bool';
      let rustField = field;
      if (name === 'pressed') {
        type = 'option:str';
        rustField = 'pressed';
      }
      if (name === 'state') {
        type = config.state;
        rustField = 'state';
      }
      if (rustField === undefined) {
        skip(`useSession field ${name}`);
      }
      const rust = context.frame.name(localName(name));
      if (this.isLeptos) {
        context.frame.lines.push(`let ${rust} = ${local}.${rustField};`);
      } else {
        context.frame.lines.push(`let ${rust} = use_memo(move || ${local}.${rustField}());`);
      }
      context.scope.set(name, { kind: 'state', rust, type, isSet: false, spelled: null, isHookSignal: true, signalType });
    }
  }

  sessionConfig(node, context) {
    let config = unwrap(node);
    if (ts.isIdentifier(config)) {
      const binding = context.scope.get(config.text);
      const isConfig = binding !== undefined && binding.kind === 'session-config';
      if (!isConfig) {
        skip(`useSession takes ${config.text}, which is no session`);
      }
      config = binding.node;
    }
    if (!isSessionConfigNode(config)) {
      skip('useSession takes something else than a session');
    }
    const values = new Map();
    for (const property of config.properties) {
      let key = null;
      let valueNode = null;
      if (ts.isPropertyAssignment(property) && ts.isIdentifier(property.name)) {
        key = property.name.text;
        valueNode = unwrap(property.initializer);
      }
      if (ts.isShorthandPropertyAssignment(property)) {
        key = property.name.text;
        valueNode = property.name;
      }
      if (key === null) {
        skip(`a session with ${kindName(property)}`);
      }
      values.set(key, valueNode);
    }
    const reducer = this.sessionFunction(values.get('reducer'), 'reducer');
    const initial = this.expression(values.get('initial'), context);
    const restingNode = values.get('resting') ?? values.get('initial');
    const resting = this.expression(restingNode, context);
    const script = this.expression(values.get('script'), context);
    const loopNode = values.get('loopAfter');
    if (loopNode === undefined) {
      skip('a session without loopAfter');
    }
    const loopAfter = this.convert(this.expression(loopNode, context), 'f64', 'loopAfter');
    const isState = initial.type.startsWith('state:') && resting.type === initial.type;
    if (!isState) {
      skip(`a session starting from a ${initial.type}`);
    }
    const isScript = script.type.startsWith('steps:');
    if (!isScript) {
      skip(`a session playing a ${script.type}`);
    }
    const actions = [...this.actionEnums.keys()];
    const hasOneAction = actions.length === 1;
    if (!hasOneAction) {
      skip(`a session among ${actions.length} action enums`);
    }
    this.useItem(SESSION_PATH, 'SessionConfig');
    let code = `SessionConfig::new(${reducer}, ${initial.code}, ${resting.code}, ${script.code}, ${loopAfter})`;
    const holdNode = values.get('holdWhile');
    if (holdNode !== undefined) {
      const hold = this.sessionFunction(holdNode, 'holdWhile');
      code = `${code}.hold_while(${hold})`;
    }
    const known = new Set(['reducer', 'initial', 'resting', 'script', 'loopAfter', 'holdWhile']);
    for (const key of values.keys()) {
      if (!known.has(key)) {
        skip(`a session with ${key}`);
      }
    }
    return { code, state: initial.type, action: actions[0] };
  }

  sessionFunction(node, key) {
    const isName = node !== undefined && ts.isIdentifier(node);
    if (!isName) {
      skip(`a session's ${key} is no function name`);
    }
    const binding = this.scope.get(node.text);
    const isFunction = binding !== undefined && binding.kind === 'fn';
    if (!isFunction) {
      skip(`a session's ${key} names ${node.text}, which is no function`);
    }
    if (binding.row !== undefined) {
      this.useItem(binding.row.path, binding.rust);
      return binding.rust;
    }
    this.translateFunction(binding);
    return binding.rust;
  }

  isSessionState(node, context) {
    if (!ts.isIdentifier(node)) {
      return false;
    }
    const binding = context.scope.get(node.text);
    return binding !== undefined && binding.kind === 'state' && String(binding.type).startsWith('state:');
  }

  sessionStateField(binding, name, context) {
    const isOutside = context.mode === 'function' || context.mode === 'list';
    if (isOutside) {
      skip(`${binding.rust}.${name} read outside the component body`);
    }
    const structName = binding.type.slice('state:'.length);
    const field = this.structs.get(structName)?.get(name);
    if (field === undefined) {
      skip(`${structName} has no field ${name}`);
    }
    const isCopied = isCopyType(field.type) || field.type.startsWith('enum:');
    let copy = '.clone()';
    if (isCopied) {
      copy = '';
    }
    if (!this.isLeptos) {
      return value(`${binding.rust}.read().${field.rust}${copy}`, field.type, 9, [binding.rust]);
    }
    const isHandler = context.mode === 'handler' && context.isEffectBody !== true;
    let method = 'with';
    if (isHandler) {
      method = 'with_untracked';
    }
    return value(`${binding.rust}.${method}(|state| state.${field.rust}${copy})`, field.type, 9, [binding.rust]);
  }

  sessionStateFields(pattern, initializer, context) {
    const binding = context.scope.get(initializer.text);
    for (const element of pattern.elements) {
      const hasRename = element.propertyName !== undefined;
      const isPlain = ts.isIdentifier(element.name) && !hasRename;
      if (!isPlain) {
        skip('session state field renamed or nested');
      }
      const name = element.name.text;
      const item = this.sessionStateField(binding, name, context);
      const rust = localName(name);
      context.frame.taken.add(rust);
      const order = context.frame.lines.length;
      const derived = { kind: 'derived', rust, type: item.type, reads: item.reads, node: element, order, glyphFunction: null };
      derived.frame = context.frame;
      derived.isWhole = false;
      derived.inRow = context.mode === 'list';
      context.scope.set(name, derived);
      if (this.isLeptos) {
        context.frame.lines.push(`let ${rust} = move || ${item.code};`);
        continue;
      }
      context.frame.lines.push(`let ${rust} = ${item.code};`);
    }
  }

  derivedField(name, item, node, context) {
    const isStruct = item.type.startsWith('struct:');
    if (isStruct) {
      item = value(`&${this.parenthesised(item, 8)}`, item.type, 8, item.reads);
      item.isRef = true;
    }
    const rust = localName(name);
    context.frame.taken.add(rust);
    const order = context.frame.lines.length;
    const derived = { kind: 'derived', rust, type: item.type, reads: item.reads, node, order, glyphFunction: null };
    derived.frame = context.frame;
    derived.isWhole = false;
    derived.inRow = context.mode === 'list';
    context.scope.set(name, derived);
    if (this.isLeptos) {
      context.frame.lines.push(`let ${rust} = move || ${item.code};`);
      return;
    }
    context.frame.lines.push(`let ${rust} = ${item.code};`);
  }

  sessionAct(binding, args, context) {
    const hasOne = args.length === 1;
    if (!hasOne) {
      skip(`act with ${args.length} arguments`);
    }
    const action = this.actionValue(args[0], binding.action, context);
    if (this.isLeptos) {
      return value(`${binding.rust}.run(${action.code})`, 'unit', 9, action.reads);
    }
    return value(`${binding.session}.act(${action.code})`, 'unit', 9, action.reads);
  }

  autoplayStepsNode(argument, context) {
    const node = unwrap(argument);
    if (node === undefined) {
      skip('useAutoplay without steps');
    }
    if (isAutoplayStepList(node)) {
      return node;
    }
    if (!ts.isIdentifier(node)) {
      skip(`useAutoplay steps from ${kindName(node)}`);
    }
    const binding = context.scope.get(node.text);
    const isSteps = binding !== undefined && binding.kind === 'autoplay-steps';
    if (!isSteps) {
      skip(`useAutoplay steps from ${node.text}`);
    }
    return binding.node;
  }

  autoplaySteps(list, context) {
    const mapped = mappedAutoplayStep(list);
    if (mapped !== null) {
      return this.mappedAutoplaySteps(mapped, context);
    }
    const steps = [];
    for (const element of list.elements) {
      const fields = autoplayStepFields(element);
      const after = this.autoplayDelay(fields.after, context);
      const run = this.autoplayAction(fields.run, 'step', context);
      steps.push(`AutoplayStep::new(${after}, ${run})`);
    }
    return `vec![${steps.join(', ')}]`;
  }

  mappedAutoplaySteps(mapped, context) {
    const plainContext = { ...context, mode: 'function' };
    const list = this.expression(mapped.list, plainContext);
    const isList = list.type.startsWith('array:') || list.type.startsWith('vec:');
    if (!isList) {
      skip(`autoplay steps mapped over a ${list.type}`);
    }
    const followsState = list.reads.length > 0;
    if (followsState) {
      skip('autoplay steps mapped over a list that follows state');
    }
    let entry = '_';
    let stepContext = context;
    const scope = new Scope(context.scope);
    if (mapped.parameter !== null) {
      const elementType = list.type.slice(list.type.indexOf(':') + 1);
      if (!isCopyType(elementType)) {
        skip(`autoplay steps mapped over a ${list.type}`);
      }
      const rust = localName(mapped.parameter);
      scope.set(mapped.parameter, { kind: 'local', rust, type: elementType });
      stepContext = { ...context, scope };
      entry = `&${rust}`;
    }
    const hasIndex = mapped.indexParameter !== null;
    let iterator = `${this.parenthesised(list, 9)}.iter()`;
    if (hasIndex) {
      const indexRust = localName(mapped.indexParameter);
      scope.set(mapped.indexParameter, { kind: 'local', rust: indexRust, type: 'i32', isPosition: true });
      iterator = `(0..).zip(${iterator})`;
      entry = `(${indexRust}, ${entry})`;
    }
    const steps = [];
    for (const node of mapped.steps) {
      const fields = autoplayStepFields(node);
      const after = this.autoplayDelay(fields.after, stepContext);
      const run = this.autoplayAction(fields.run, 'step', stepContext);
      steps.push(`AutoplayStep::new(${after}, ${run})`);
    }
    if (mapped.isFlat) {
      return `${iterator}.flat_map(|${entry}| [${steps.join(', ')}]).collect::<Vec<_>>()`;
    }
    return `${iterator}.map(|${entry}| ${steps[0]}).collect::<Vec<_>>()`;
  }

  autoplayDelay(node, context) {
    const plainContext = { ...context, mode: 'function' };
    const item = this.expression(node, plainContext);
    const followsState = item.reads.length > 0;
    if (followsState) {
      skip('autoplay delay that follows state');
    }
    return this.convert(item, 'f64', 'useAutoplay');
  }

  autoplayAction(node, name, context) {
    const expression = unwrap(node);
    if (ts.isIdentifier(expression)) {
      return this.handedHandler(expression, `autoplay ${name}`, context);
    }
    const isArrow = ts.isArrowFunction(expression) && expression.parameters.length === 0;
    if (!isArrow) {
      skip(`autoplay ${name} set to ${kindName(expression)}`);
    }
    const scope = new Scope(context.scope);
    const handlerContext = { scope, mode: 'handler', frame: context.frame, returns: undefined };
    const statements = statementsOf(expression.body);
    const lines = this.inlineHandlerLines(statements, handlerContext, expression.body);
    const isOneLine = lines.length === 1;
    if (isOneLine) {
      const line = lines[0].trim().replace(/;$/, '');
      return `move || ${line}`;
    }
    return `move || {\n${lines.join('\n')}\n}`;
  }

  handedHandler(name, owner, context) {
    const binding = context.scope.get(name.text);
    const isHandler = binding !== undefined && binding.kind === 'handler';
    if (!isHandler) {
      skip(`${owner} set to ${name.text}`);
    }
    const takesArguments = binding.params.length > 0;
    if (takesArguments) {
      skip(`${owner} set to ${binding.rust}, which takes arguments`);
    }
    binding.calls += 1;
    binding.delayedCalls = (binding.delayedCalls ?? 0) + 1;
    return binding.rust;
  }

  autoplayOptions(argument, context) {
    let code = 'AutoplayOptions::new()';
    if (argument === undefined) {
      return code;
    }
    const node = unwrap(argument);
    if (!ts.isObjectLiteralExpression(node)) {
      skip('useAutoplay options that are no object');
    }
    for (const property of node.properties) {
      const isAssignment = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      if (!isAssignment) {
        skip('useAutoplay option that is not a plain field');
      }
      const name = property.name.text;
      if (name === 'loopAfter') {
        const delay = this.autoplayDelay(property.initializer, context);
        code += `.loop_after(${delay})`;
        continue;
      }
      if (name === 'onReset') {
        const reset = this.autoplayAction(property.initializer, 'onReset', context);
        code += `.on_reset(${reset})`;
        continue;
      }
      if (name === 'isEnabled') {
        const enabled = this.autoplayEnabled(property.initializer, context);
        code += `.enabled(${enabled})`;
        continue;
      }
      skip(`useAutoplay option ${name}`);
    }
    return code;
  }

  autoplayEnabled(node, context) {
    const item = this.expression(node, context);
    if (item.type !== 'bool') {
      skip(`useAutoplay isEnabled set to a ${item.type}`);
    }
    const followsState = item.reads.length > 0;
    const isLeptosSignal = this.isLeptos && followsState;
    if (isLeptosSignal) {
      return derivedSignal(item.code);
    }
    return item.code;
  }

  autoplayTag(body, pattern, context) {
    let tag = null;
    for (const use of refUses(body, 'ref')) {
      const holder = use.parent;
      const isPatternName = ts.isBindingElement(holder) && holder.parent === pattern;
      if (isPatternName) {
        continue;
      }
      const isAttributeName = ts.isJsxAttribute(holder) && holder.name === use;
      if (isAttributeName) {
        continue;
      }
      const isRefAttribute = ts.isJsxExpression(holder) && ts.isJsxAttribute(holder.parent) && holder.parent.name.getText() === 'ref';
      if (isRefAttribute) {
        const opening = holder.parent.parent.parent;
        const tagName = opening.tagName.getText();
        const isIntrinsic = /^[a-z]+$/.test(tagName);
        if (!isIntrinsic) {
          skip(`useAutoplay ref on <${tagName}>`);
        }
        if (tag !== null) {
          skip('useAutoplay ref on two elements');
        }
        tag = tagName;
        continue;
      }
      const isCall = ts.isCallExpression(holder) && ts.isIdentifier(holder.expression);
      let callee;
      if (isCall) {
        callee = context.scope.get(holder.expression.text);
      }
      const isKeptHeight = callee !== undefined && callee.kind === 'kept-height-hook';
      if (!isKeptHeight) {
        skip('useAutoplay ref used for more than its element and its kept height');
      }
    }
    if (tag === null) {
      skip('useAutoplay ref on no element');
    }
    return tag;
  }

  keptHeight(statement, context) {
    if (!ts.isExpressionStatement(statement)) {
      return false;
    }
    const call = unwrap(statement.expression);
    const isNamedCall = ts.isCallExpression(call) && ts.isIdentifier(call.expression);
    if (!isNamedCall) {
      return false;
    }
    const binding = context.scope.get(call.expression.text);
    const isKeptHeight = binding !== undefined && binding.kind === 'kept-height-hook';
    if (!isKeptHeight) {
      return false;
    }
    const target = unwrap(call.arguments[0]);
    const isName = target !== undefined && ts.isIdentifier(target);
    if (!isName) {
      skip('useKeptHeight on something else than a name');
    }
    const ref = context.scope.get(target.text);
    const isAutoplayRef = ref !== undefined && ref.kind === 'autoplay-ref';
    if (!isAutoplayRef) {
      skip(`useKeptHeight on ${target.text}, which no useAutoplay gives`);
    }
    this.useItem(binding.row.path, 'use_kept_height');
    if (this.isLeptos) {
      context.frame.lines.push(`use_kept_height(${ref.autoplay}.node_ref);`);
      return true;
    }
    const kept = context.frame.name('kept');
    ref.kept = kept;
    context.frame.lines.push(`let ${kept} = use_kept_height();`);
    return true;
  }

  autoplayRefAttrs(initializer, context) {
    const expression = initializer?.expression;
    const isName = expression !== undefined && ts.isIdentifier(expression);
    let ref;
    if (isName) {
      ref = context.scope.get(expression.text);
    }
    const isAutoplayRef = ref !== undefined && ref.kind === 'autoplay-ref';
    if (!isAutoplayRef) {
      skip('attribute ref');
    }
    if (this.isLeptos) {
      return [{ kind: 'raw', code: `node_ref=${ref.autoplay}.node_ref` }];
    }
    const attrs = [{ kind: 'raw', code: `"data-ndekoui-autoplay": ${ref.autoplay}.mark()` }];
    if (ref.kept === null) {
      attrs.push({ kind: 'raw', code: `onmounted: move |event| ${ref.autoplay}.on_mounted(event)` });
      return attrs;
    }
    attrs.push({ kind: 'raw', code: `"data-ndekoui-kept-height": ${ref.kept}.mark()` });
    const mounted = [
      'onmounted: move |event| {',
      `    ${ref.autoplay}.on_mounted(event.clone());`,
      `    ${ref.kept}.on_mounted(event);`,
      '}',
    ];
    attrs.push({ kind: 'raw', code: mounted.join('\n') });
    return attrs;
  }

  press(binding, declaration, call, context) {
    const pattern = declaration.name;
    if (!ts.isObjectBindingPattern(pattern)) {
      skip('usePress into something else than an object pattern');
    }
    const key = this.pressKey(call);
    const locals = new Map([['pressed', '_'], ['press', '_']]);
    for (const element of pattern.elements) {
      const hasRename = element.propertyName !== undefined;
      const isName = ts.isIdentifier(element.name);
      const isPlain = isName && !hasRename;
      if (!isPlain) {
        skip('usePress field renamed or nested');
      }
      const name = element.name.text;
      if (!locals.has(name)) {
        skip(`usePress field ${name}`);
      }
      const rust = context.frame.name(localName(name));
      locals.set(name, rust);
      if (name === 'pressed') {
        let signalType = 'ReadSignal';
        if (this.isLeptos) {
          signalType = 'Signal';
        }
        context.scope.set(name, { kind: 'state', rust, type: `option:${key.type}`, isSet: false, spelled: null, isHookSignal: true, signalType });
        continue;
      }
      context.scope.set(name, { kind: 'press', rust, keyType: key.type });
    }
    this.useItem(binding.row.path, 'use_press');
    const pair = `(${locals.get('pressed')}, ${locals.get('press')})`;
    context.frame.lines.push(`let ${pair} = use_press::<${key.rust}>();`);
  }

  pressKey(call) {
    const [typeArgument] = call.typeArguments ?? [];
    if (typeArgument === undefined) {
      skip('usePress without a key type');
    }
    const isString = typeArgument.kind === ts.SyntaxKind.StringKeyword;
    const isLiteral = ts.isLiteralTypeNode(typeArgument) && ts.isStringLiteral(typeArgument.literal);
    const isText = isString || isLiteral;
    if (isText) {
      return { type: 'String', rust: 'String' };
    }
    const typed = this.typeOf(typeArgument, 'usePress');
    const isEnum = typed.type.startsWith('enum:');
    if (!isEnum) {
      skip(`usePress keyed by ${typed.type}`);
    }
    return typed;
  }

  pressCall(binding, args, context) {
    if (args.length !== 1) {
      skip(`${binding.rust} called with ${args.length} arguments`);
    }
    const [argument] = args;
    const item = this.expression(argument, context);
    const isEnumKey = binding.keyType.startsWith('enum:');
    const isVariantText = isEnumKey && isTextLiteral(unwrap(argument));
    let code = null;
    if (isVariantText) {
      code = this.enumValue(binding.keyType, unwrap(argument), binding.rust);
    } else {
      code = this.convert(item, binding.keyType, binding.rust);
    }
    let method = 'call';
    if (this.isLeptos) {
      method = 'run';
    }
    return value(`${binding.rust}.${method}(${code})`, 'unit', 9, item.reads);
  }

  structHook(binding, declaration, call, context) {
    const pattern = declaration.name;
    if (!ts.isObjectBindingPattern(pattern)) {
      skip(`${binding.rust} into something else than an object pattern`);
    }
    const local = localName(binding.local);
    const options = this.structHookOptions(binding, call, context);
    this.useItem(binding.row.path, binding.rust);
    this.useItem(binding.row.path, binding.options.struct);
    context.frame.taken.add(local);
    context.frame.lines.push(`let ${local} = ${binding.rust}(${options});`);
    for (const element of pattern.elements) {
      const hasRename = element.propertyName !== undefined;
      const isName = ts.isIdentifier(element.name);
      const isPlain = isName && !hasRename;
      if (!isPlain) {
        skip(`${binding.rust} field renamed or nested`);
      }
      const name = element.name.text;
      const field = binding.returns[name];
      if (field === undefined) {
        skip(`${binding.rust} field ${name}`);
      }
      if (field.kind === 'signal') {
        const rust = localName(name);
        context.frame.taken.add(rust);
        context.frame.lines.push(`let ${rust} = ${local}.${field.rust};`);
        context.scope.set(name, { kind: 'state', rust, type: field.type, isSet: false, spelled: null, isHookSignal: true });
        continue;
      }
      context.scope.set(name, { kind: 'hook-method', rust: `${local}.${field.rust}`, params: field.params });
    }
  }

  timeouts(binding, declaration, context) {
    const pattern = declaration.name;
    if (!ts.isObjectBindingPattern(pattern)) {
      skip('useTimeouts into something else than an object pattern');
    }
    this.useItem(binding.row.path, 'use_timeouts');
    const local = context.frame.name('timeouts');
    context.frame.lines.push(`let ${local} = use_timeouts();`);
    const methods = {
      schedule: { rust: 'schedule', params: ['task', 'u64'] },
      clearAll: { rust: 'clear_all', params: [] },
    };
    for (const element of pattern.elements) {
      const hasRename = element.propertyName !== undefined;
      const isName = ts.isIdentifier(element.name);
      const isPlain = isName && !hasRename;
      if (!isPlain) {
        skip('useTimeouts field renamed or nested');
      }
      const name = element.name.text;
      const method = methods[name];
      if (method === undefined) {
        skip(`useTimeouts field ${name}`);
      }
      context.scope.set(name, { kind: 'hook-method', rust: `${local}.${method.rust}`, params: method.params });
    }
  }

  structHookOptions(binding, call, context) {
    const [argument] = call.arguments;
    const isObject = argument !== undefined && ts.isObjectLiteralExpression(unwrap(argument));
    if (!isObject) {
      skip(`${binding.rust} without an options object`);
    }
    const given = new Map();
    for (const property of unwrap(argument).properties) {
      const isAssignment = ts.isPropertyAssignment(property) && ts.isIdentifier(property.name);
      if (!isAssignment) {
        skip(`${binding.rust} option that is not a plain field`);
      }
      given.set(property.name.text, property.initializer);
    }
    const fields = [];
    for (const [name, field] of Object.entries(binding.options.fields)) {
      const initializer = given.get(name);
      given.delete(name);
      const code = this.structHookOption(binding, name, field, initializer, context);
      fields.push(`${field.rust}: ${code}`);
    }
    for (const name of given.keys()) {
      skip(`${binding.rust} option ${name}`);
    }
    return `${binding.options.struct} { ${fields.join(', ')} }`;
  }

  structHookOption(binding, name, field, initializer, context) {
    const isOptional = field.type.startsWith('option:');
    const isLeftOut = initializer === undefined;
    if (isLeftOut && isOptional) {
      return 'None';
    }
    if (isLeftOut) {
      return field.default;
    }
    if (field.type === 'f64') {
      const plainContext = { ...context, mode: 'function' };
      const item = this.expression(initializer, plainContext);
      return this.convert(item, 'f64', `${binding.rust}'s ${name}`);
    }
    if (field.type === 'option:vec:f64') {
      const elements = this.constantNumbers(binding, name, initializer);
      const owner = { rust: binding.rust };
      const codes = elements.map((element) => this.numberLiteralCode(owner, name, element));
      return `Some(vec![${codes.join(', ')}])`;
    }
    skip(`${binding.rust} option of type ${field.type}`);
  }

  constantNumbers(binding, name, initializer) {
    let inner = unwrap(initializer);
    if (ts.isIdentifier(inner)) {
      const declared = this.moduleInitializerOf(inner.text);
      if (declared === null) {
        skip(`${binding.rust}'s ${name} set to ${inner.text}`);
      }
      this.dropInlinedConstant(binding, inner.text);
      inner = unwrap(declared);
    }
    if (!ts.isArrayLiteralExpression(inner)) {
      skip(`${binding.rust}'s ${name} is not a list`);
    }
    return [...inner.elements];
  }

  dropInlinedConstant(binding, name) {
    const uses = refUses(this.source, name);
    const isOnlyUse = uses.length === 1;
    if (!isOnlyUse) {
      skip(`${binding.rust}'s ${name} read elsewhere too`);
    }
    const constant = this.scope.get(name);
    const prefix = `const ${constant.rust}:`;
    const isOther = (item) => item.code === undefined || !item.code.startsWith(prefix);
    this.items = this.items.filter(isOther);
  }

  moduleInitializerOf(name) {
    for (const statement of this.source.statements) {
      if (!ts.isVariableStatement(statement)) {
        continue;
      }
      for (const declaration of statement.declarationList.declarations) {
        const isNamed = ts.isIdentifier(declaration.name) && declaration.name.text === name;
        if (isNamed) {
          return declaration.initializer ?? null;
        }
      }
    }
    return null;
  }

  hookMethodCall(binding, args, context) {
    const takesAll = args.length === binding.params.length;
    if (!takesAll) {
      skip(`${binding.rust} called with ${args.length} arguments`);
    }
    const codes = [];
    const reads = [];
    for (const [index, argument] of args.entries()) {
      const type = binding.params[index];
      if (type === 'task') {
        codes.push(this.autoplayAction(argument, 'task', context));
        continue;
      }
      const item = this.expression(argument, context);
      reads.push(...item.reads);
      codes.push(this.hookArgument(binding, type, item));
    }
    return value(`${binding.rust}(${codes.join(', ')})`, 'unit', 9, [...new Set(reads)]);
  }

  hookArgument(binding, type, item) {
    if (type === '&str') {
      if (item.borrow !== undefined) {
        return item.borrow;
      }
      if (item.type === 'String') {
        return `&${this.parenthesised(item, 9)}`;
      }
      if (item.type === 'str') {
        return item.code;
      }
      skip(`${binding.rust} given a ${item.type} for a text`);
    }
    if (type === 'usize') {
      return this.convert(item, 'usize', `${binding.rust}'s index`);
    }
    if (type === 'u64') {
      return this.convert(item, 'u64', `${binding.rust}'s delay`);
    }
    skip(`${binding.rust} given a ${item.type} for a ${type}`);
  }

  hookMethodHandler(binding, name, valueType, context) {
    const takesNothing = binding.params.length === 0;
    if (takesNothing) {
      return value(`move |_| ${binding.rust}()`, 'handler', 0);
    }
    const [param] = binding.params;
    const isOne = binding.params.length === 1;
    const isSameValue = isOne && param === valueType;
    if (!isSameValue) {
      skip(`event ${name} set to ${binding.rust}, which takes ${binding.params.join(', ')}`);
    }
    const spelled = rustTypeOf(valueType);
    const code = `move |value: ${spelled}| ${binding.rust}(value)`;
    const hoisted = context.frame.hoist(snake(`${name.slice(2)}_handler`), code);
    return value(hoisted, 'handler');
  }

  rawEventHandler(prop, name, initializer, context) {
    if (prop.rawEvent === undefined) {
      return null;
    }
    const expression = unwrap(initializer?.expression);
    const isArrow = expression !== undefined && ts.isArrowFunction(expression);
    if (!isArrow) {
      return null;
    }
    const [parameter] = expression.parameters;
    const isOneName = expression.parameters.length === 1 && ts.isIdentifier(parameter.name);
    const body = unwrap(expression.body);
    const isCall = ts.isCallExpression(body) && ts.isIdentifier(body.expression);
    const isShape = isOneName && isCall;
    if (!isShape) {
      return null;
    }
    const binding = context.scope.get(body.expression.text);
    const isMethod = binding !== undefined && binding.kind === 'hook-method';
    if (!isMethod) {
      return null;
    }
    const [eventArgument, ...rest] = body.arguments;
    const passesEvent = eventArgument !== undefined && ts.isIdentifier(eventArgument) && eventArgument.text === parameter.name.text;
    const takesEvent = binding.params[0] === 'input-event';
    const isRaw = passesEvent && takesEvent;
    if (!isRaw) {
      return null;
    }
    const takesAll = rest.length === binding.params.length - 1;
    if (!takesAll) {
      skip(`${binding.rust} called with ${body.arguments.length} arguments`);
    }
    const handlerContext = { scope: context.scope, mode: 'handler', frame: context.frame, returns: undefined };
    const codes = ['&event'];
    for (const [index, argument] of rest.entries()) {
      const item = this.expression(argument, handlerContext);
      codes.push(this.hookArgument(binding, binding.params[index + 1], item));
    }
    let parameterText = 'event';
    if (!this.isLeptos) {
      parameterText = 'event: FormEvent';
    }
    const handler = value(`move |${parameterText}| ${binding.rust}(${codes.join(', ')})`, 'handler', 0);
    return { kind: 'event', rust: prop.rawEvent[this.flavour], handler };
  }

  focusRef(declaration, call, context) {
    if (!ts.isIdentifier(declaration.name)) {
      skip('useRef into a pattern');
    }
    const typeArguments = call.typeArguments ?? [];
    const typeName = typeArguments[0];
    const isInputType = typeName !== undefined && ts.isTypeReferenceNode(typeName) && typeName.typeName.getText() === 'HTMLInputElement';
    if (!isInputType) {
      skip('useRef of something other than an input');
    }
    const name = declaration.name.text;
    const body = declaration.parent.parent.parent;
    const isFocusOnly = refUses(body, name).every(isFocusRefUse);
    if (!isFocusOnly) {
      skip(`ref ${name} read for more than focus`);
    }
    const rust = localName(name);
    context.scope.set(name, { kind: 'focus-ref', rust });
    context.frame.taken.add(rust);
    if (this.isLeptos) {
      context.frame.lines.push(`let ${rust} = NodeRef::<leptos::html::Input>::new();`);
      return;
    }
    context.frame.lines.push(`let mut ${rust} = use_signal(|| None::<std::rc::Rc<MountedData>>);`);
  }

  focusCall(call, context) {
    const target = focusTarget(call);
    if (target === null) {
      return null;
    }
    const binding = context.scope.get(target);
    const isFocusRef = binding !== undefined && binding.kind === 'focus-ref';
    if (!isFocusRef) {
      return null;
    }
    if (this.isLeptos) {
      return [
        `if let Some(element) = ${binding.rust}.get_untracked() {`,
        '    let _ = element.focus();',
        '}',
      ];
    }
    return [
      `if let Some(element) = ${binding.rust}() {`,
      '    spawn(async move {',
      '        let _ = element.set_focus(true).await;',
      '    });',
      '}',
    ];
  }

  effectCall(statement, scope) {
    if (!ts.isExpressionStatement(statement)) {
      return null;
    }
    const call = unwrap(statement.expression);
    const isNamedCall = ts.isCallExpression(call) && ts.isIdentifier(call.expression);
    if (!isNamedCall) {
      return null;
    }
    const binding = scope.get(call.expression.text);
    const isEffect = binding !== undefined && binding.kind === 'hook' && binding.name === 'useEffect';
    if (!isEffect) {
      return null;
    }
    return call;
  }

  effect(call, context) {
    const [callback, dependencies] = call.arguments;
    const callbackNode = unwrap(callback);
    const isBlockArrow =
      callbackNode !== undefined &&
      ts.isArrowFunction(callbackNode) &&
      callbackNode.parameters.length === 0 &&
      ts.isBlock(callbackNode.body);
    if (!isBlockArrow) {
      skip('useEffect without a block arrow');
    }
    const list = unwrap(dependencies);
    const hasList = list !== undefined && ts.isArrayLiteralExpression(list);
    if (!hasList) {
      skip('useEffect without a dependency list');
    }
    if (list.elements.length === 0) {
      skip('useEffect that runs once');
    }
    const record = { hasCleanup: false };
    const scope = new Scope(context.scope);
    const effectContext = {
      scope,
      mode: 'handler',
      frame: context.frame,
      returns: undefined,
      effect: record,
      isEffectBody: true,
    };
    const body = callbackNode.body;
    const lead = this.effectLead(body, list, effectContext);
    const lines = this.block(body.statements, effectContext, 1);
    let opening = null;
    if (this.isLeptos) {
      opening = 'Effect::new(move |_| {';
    } else if (record.hasCleanup) {
      this.useCrate('effect::use_cleanup_effect');
      opening = 'use_cleanup_effect(move || {';
    } else {
      opening = 'use_effect(move || {';
    }
    const leadLines = lead.map((line) => `    ${line}`);
    return [opening, ...leadLines, ...lines, '});'];
  }

  effectLead(body, list, context) {
    const derived = this.effectDerived(body, list, context);
    const lines = [];
    for (const binding of derived) {
      const item = this.expression(binding.node, context);
      lines.push(`let ${binding.rust} = ${item.code};`);
    }
    const direct = directNames(body);
    for (const element of list.elements) {
      const dependency = unwrap(element);
      if (!ts.isIdentifier(dependency)) {
        skip(`useEffect dependency ${kindName(dependency)}`);
      }
      const binding = context.scope.get(dependency.text);
      if (binding === undefined) {
        skip(`unknown useEffect dependency ${dependency.text}`);
      }
      const isState = binding.kind === 'state';
      const isRead = direct.has(dependency.text);
      const isTrackedAlone = isState && !isRead;
      if (isTrackedAlone) {
        lines.push(this.trackLine(binding));
        continue;
      }
      const isDerived = binding.kind === 'derived';
      const isComputed = derived.includes(binding);
      const isUnreadDerived = isDerived && !isComputed;
      if (isUnreadDerived) {
        skip(`useEffect dependency ${dependency.text} unread in its body`);
      }
    }
    return lines;
  }

  effectDerived(body, list, context) {
    const found = new Set();
    const visit = (node) => {
      if (ts.isIdentifier(node)) {
        const binding = context.scope.get(node.text);
        const isDerived = binding !== undefined && binding.kind === 'derived';
        const isNew = isDerived && !found.has(binding);
        if (isNew) {
          found.add(binding);
          visit(binding.node);
        }
      }
      ts.forEachChild(node, visit);
    };
    visit(body);
    visit(list);
    const ordered = [...found];
    ordered.sort((first, second) => first.order - second.order);
    return ordered;
  }

  trackLine(state) {
    if (this.isLeptos) {
      return `${state.rust}.track();`;
    }
    return `let _ = ${state.rust}.read();`;
  }

  effectReturn(statement, context) {
    const returned = statement.expression;
    if (returned === undefined) {
      return ['return;'];
    }
    const cleanup = unwrap(returned);
    const isArrow = ts.isArrowFunction(cleanup) && cleanup.parameters.length === 0;
    if (!isArrow) {
      skip(`useEffect returns ${kindName(cleanup)}`);
    }
    const cleanupContext = { ...context, scope: new Scope(context.scope), isEffectBody: false };
    const statements = statementsOf(cleanup.body);
    const lines = this.inlineHandlerLines(statements, cleanupContext, cleanup.body);
    context.effect.hasCleanup = true;
    if (!this.isLeptos) {
      this.useCrate('effect::on_cleanup');
    }
    return closureCall('on_cleanup(', lines, ');');
  }

  timerStart(node, context) {
    const call = unwrap(node);
    const kind = timerKindOf(call, ['setTimeout', 'setInterval']);
    if (kind === null) {
      return null;
    }
    if (context.isEffectBody !== true) {
      skip(`${kind} outside an effect`);
    }
    const [callback, delay] = call.arguments;
    const callbackNode = unwrap(callback);
    const isArrow =
      callbackNode !== undefined &&
      (ts.isArrowFunction(callbackNode) || ts.isFunctionExpression(callbackNode)) &&
      callbackNode.parameters.length === 0;
    if (!isArrow) {
      skip(`${kind} without an arrow`);
    }
    if (delay === undefined) {
      skip(`${kind} without a delay`);
    }
    const delayItem = this.expression(delay, context);
    const delayCode = this.convert(delayItem, 'u64', `${kind}'s delay`);
    const callbackContext = { ...context, scope: new Scope(context.scope), isEffectBody: false };
    const statements = statementsOf(callbackNode.body);
    const lines = this.inlineHandlerLines(statements, callbackContext, callbackNode.body);
    let start = 'start_timeout';
    if (kind === 'setInterval') {
      start = 'start_interval';
    }
    this.useCrate(`effect::${start}`);
    return closureCall(`${start}(`, lines, `, ${delayCode});`);
  }

  delayedHandlerCall(call, context) {
    if (context.isEffectBody === true) {
      return null;
    }
    const name = delayedHandlerName(call);
    if (name === null) {
      return null;
    }
    const binding = context.scope.get(name);
    const isHandler = binding !== undefined && binding.kind === 'handler';
    if (!isHandler) {
      return null;
    }
    if (binding.params.length > 0) {
      skip(`setTimeout of ${binding.rust}, which takes values`);
    }
    const delay = call.arguments[1];
    if (delay === undefined) {
      skip('setTimeout without a delay');
    }
    const delayItem = this.expression(delay, context);
    const delayCode = this.convert(delayItem, 'u64', "setTimeout's delay");
    this.useCrate('effect::start_timeout');
    return `start_timeout(${binding.rust}, ${delayCode});`;
  }

  timerClear(call, context) {
    const kind = timerKindOf(call, ['clearTimeout', 'clearInterval']);
    if (kind === null) {
      return null;
    }
    const [argument] = call.arguments;
    const timer = unwrap(argument);
    const isName = timer !== undefined && ts.isIdentifier(timer);
    if (!isName) {
      skip(`${kind} of something else than a timer`);
    }
    const binding = context.scope.get(timer.text);
    const isTimer = binding !== undefined && binding.kind === 'timer';
    if (!isTimer) {
      skip(`${kind} of ${timer.text}, which no effect started`);
    }
    return `${binding.rust}.clear();`;
  }

  isTimerDelay(name) {
    let found = false;
    const visit = (node) => {
      const kind = timerKindOf(node, ['setTimeout', 'setInterval']);
      if (kind !== null) {
        const delay = node.arguments[1];
        const isName = delay !== undefined && ts.isIdentifier(delay) && delay.text === name;
        if (isName) {
          found = true;
        }
      }
      ts.forEachChild(node, visit);
    };
    visit(this.source);
    return found;
  }

  glyphFunctionOf(node, context) {
    const call = unwrap(node);
    const isNamedCall = ts.isCallExpression(call) && ts.isIdentifier(call.expression);
    if (!isNamedCall) {
      return null;
    }
    const binding = context.scope.get(call.expression.text);
    const isGlyph = binding !== undefined && binding.kind === 'fn' && binding.glyph !== null;
    if (!isGlyph) {
      return null;
    }
    return binding;
  }

  glyphView(node, context) {
    const isProperty = ts.isPropertyAccessExpression(node) && ts.isIdentifier(node.expression);
    if (!isProperty) {
      return null;
    }
    const binding = context.scope.get(node.expression.text);
    const isGlyphRow = binding !== undefined && binding.kind === 'glyph-row';
    if (!isGlyphRow) {
      return null;
    }
    const field = node.name.text;
    const drawsField = binding.glyphFunction.glyph.fields.has(field);
    if (!drawsField) {
      return null;
    }
    const rust = this.glyphViewFunction(binding.glyphFunction, field);
    return { type: 'view-call', code: `${rust}(${binding.rust})` };
  }

  glyphViewFunction(binding, field) {
    const glyph = binding.glyph;
    const known = glyph.views.get(field);
    if (known !== undefined) {
      return known;
    }
    const base = binding.rust.replace(/_of$/, '');
    const rust = this.helperName(`${base}_${snake(field)}`);
    const entries = glyph.fields.get(field);
    const lastIndex = entries.length - 1;
    const outerFrame = this.currentFrame;
    const arms = [];
    for (let index = 0; index < entries.length; index++) {
      const entry = entries[index];
      const isLast = index === lastIndex;
      let pattern = rustString(entry.key);
      if (isLast) {
        pattern = '_';
      }
      const frame = new Frame();
      const context = { scope: new Scope(this.scope), mode: 'list', frame, returns: undefined };
      this.currentFrame = frame;
      const tree = this.jsxRoot(entry.node, context);
      arms.push(...this.glyphArm(pattern, tree));
      const hoists = frame.lines.length > 0;
      if (hoists) {
        skip(`${binding.rust}'s ${field} needs values of its own`);
      }
    }
    this.currentFrame = outerFrame;
    const returnType = this.texts.recordViewType;
    const lines = [`fn ${rust}(key: &str) -> ${returnType} {`, '    match key {', ...arms, '    }', '}'];
    this.items.push({ order: binding.node.pos + 1, code: lines.join('\n') });
    glyph.views.set(field, rust);
    return rust;
  }

  glyphArm(pattern, tree) {
    const pad = '        ';
    if (!this.isLeptos) {
      const lines = this.dioxusNode(tree, 3);
      return [`${pad}${pattern} => rsx! {`, ...lines, `${pad}},`];
    }
    const lines = this.leptosView(tree, 2);
    const first = lines[0].trim();
    const isOneLine = lines.length === 1;
    if (isOneLine) {
      return [`${pad}${pattern} => ${first}.into_any(),`];
    }
    const middle = lines.slice(1, -1);
    return [`${pad}${pattern} => ${first}`, ...middle, `${pad}}.into_any(),`];
  }

  clipboardHandlerBody(statements, context) {
    let attempted = statements;
    let caught = [];
    const isTry = statements.length === 1 && ts.isTryStatement(statements[0]);
    if (isTry) {
      const statement = statements[0];
      const hasFinally = statement.finallyBlock !== undefined;
      if (hasFinally) {
        skip('async handler with finally');
      }
      const catchClause = statement.catchClause;
      const readsError = catchClause !== undefined && catchClause.variableDeclaration !== undefined;
      if (readsError) {
        skip('async handler that reads its error');
      }
      attempted = statement.tryBlock.statements;
      if (catchClause !== undefined) {
        caught = catchClause.block.statements;
      }
    }
    const [first, ...rest] = attempted;
    const text = clipboardTextOf(first);
    if (text === null) {
      skip('async handler that does not start by copying a text');
    }
    const item = this.expression(text, context);
    const isCopiedText = isText(item.type);
    if (!isCopiedText) {
      skip(`copy of a ${item.type}`);
    }
    let argument = null;
    let spawner = null;
    if (this.isLeptos) {
      argument = item.code;
      if (item.type === 'String') {
        argument = `&${this.parenthesised(item, 9)}`;
      }
      spawner = 'spawn_local';
      this.useExternal('use leptos::task::spawn_local;');
    } else {
      argument = this.convert(item, 'String', 'the copied text');
      spawner = 'spawn';
    }
    this.useCrate('clipboard::write_text');
    const caughtLines = this.block(caught, context, 2);
    const restLines = this.block(rest, context, 1);
    return [
      `    ${spawner}(async move {`,
      `        let has_written = write_text(${argument}).await;`,
      '        if !has_written {',
      ...caughtLines.map((line) => `    ${line}`),
      '            return;',
      '        }',
      ...restLines.map((line) => `    ${line}`),
      '    });',
    ];
  }

  useExternal(line) {
    this.externalUses = this.externalUses ?? new Set();
    this.externalUses.add(line);
  }

  reducedMotion(declaration, context) {
    if (!ts.isIdentifier(declaration.name)) {
      skip('usePrefersReducedMotion into a pattern');
    }
    this.useCrate('use_prefers_reduced_motion');
    const rust = localName(declaration.name.text);
    const binding = { kind: 'state', rust, type: 'bool', isSet: false, spelled: null };
    context.scope.set(declaration.name.text, binding);
    context.frame.taken.add(rust);
    context.frame.lines.push(`let ${rust} = use_prefers_reduced_motion();`);
  }

  state(declaration, call, context, states) {
    const pattern = declaration.name;
    const isPair = ts.isArrayBindingPattern(pattern) && pattern.elements.length === 2;
    if (!isPair) {
      skip('useState into another pattern');
    }
    const [valueElement, setterElement] = pattern.elements;
    const areNames = ts.isBindingElement(valueElement) && ts.isBindingElement(setterElement);
    if (!areNames) {
      skip('useState with a hole');
    }
    const [initial] = call.arguments;
    if (initial === undefined) {
      skip('useState without a value');
    }
    const isLazy = ts.isArrowFunction(unwrap(initial)) || ts.isFunctionExpression(unwrap(initial));
    if (isLazy) {
      skip('useState with a function');
    }
    const plainContext = { ...context, mode: 'function' };
    const [typeArgument] = call.typeArguments ?? [];
    const texts = textListStart(unwrap(initial), typeArgument);
    if (texts !== null) {
      this.textListState(valueElement, setterElement, texts, context, states);
      return;
    }
    const enumList = this.emptyEnumListType(unwrap(initial), typeArgument);
    if (enumList !== null) {
      this.textListState(valueElement, setterElement, 'Vec::new()', context, states, enumList);
      return;
    }
    const constantEnumList = this.constantEnumListState(unwrap(initial), typeArgument, plainContext);
    if (constantEnumList !== null) {
      const { enumType, item } = constantEnumList;
      this.textListState(valueElement, setterElement, `${item.code}.to_vec()`, context, states, enumType);
      return;
    }
    const start = this.expression(initial, plainContext);
    let type = start.type;
    let spelled = null;
    const nullable = nullableInner(typeArgument);
    if (nullable !== null) {
      const typed = this.typeOf(nullable, 'useState');
      type = `option:${typed.type}`;
      spelled = `Option<${typed.rust}>`;
    }
    const isPlainType = typeArgument !== undefined && nullable === null;
    if (isPlainType) {
      const typed = this.typeOf(typeArgument, 'useState');
      type = typed.type;
      spelled = typed.rust;
    }
    const name = valueElement.name.text;
    const isWholeNumber = type === 'i32';
    const isCount = isWholeNumber && this.passesAsCount(name);
    if (isCount) {
      type = 'usize';
    }
    const isListIndex = isWholeNumber && this.indexesConstantList(name);
    if (isListIndex) {
      type = 'usize';
    }
    const isText = type === 'str';
    const isOwned = isText && this.setsFromValue(setterElement.name.text);
    if (isOwned) {
      type = 'String';
    }
    const isSimple = ['bool', 'i32', 'usize', 'f64', 'str', 'String'].includes(type);
    const isEnum = type.startsWith('enum:');
    const isOptional = type.startsWith('option:');
    let optionalInner = '';
    if (isOptional) {
      optionalInner = type.slice('option:'.length);
    }
    const isSimpleInner = ['bool', 'i32', 'usize', 'f64', 'str'].includes(optionalInner);
    const isEnumInner = optionalInner.startsWith('enum:');
    const isOptionalState = isSimpleInner || isEnumInner;
    const isStructState = type.startsWith('struct:') && this.isStateCopy(type.slice('struct:'.length));
    const isStateType = isSimple || isEnum || isOptionalState || isStructState;
    if (!isStateType) {
      skip(`useState of a ${type}`);
    }
    const rust = localName(name);
    const binding = { kind: 'state', rust, type, isSet: false, spelled };
    context.scope.set(name, binding);
    context.scope.set(setterElement.name.text, { kind: 'setter', state: binding });
    context.frame.taken.add(rust);
    const startCode = this.convert(start, type, `${rust}'s start`);
    binding.start = startCode;
    states.push(binding);
  }

  textListState(valueElement, setterElement, start, context, states, enumType = null) {
    const name = valueElement.name.text;
    const rust = localName(name);
    let type = 'vec:String';
    let entry = 'String';
    if (enumType !== null) {
      type = `vec:enum:${enumType.name}`;
      entry = enumType.name;
    }
    const binding = { kind: 'state', rust, type, isSet: false, spelled: null };
    context.scope.set(name, binding);
    context.scope.set(setterElement.name.text, { kind: 'setter', state: binding });
    context.frame.taken.add(rust);
    binding.start = start;
    const isEmpty = start === 'Vec::new()';
    if (isEmpty) {
      binding.spelled = `Vec<${entry}>`;
      binding.startFunction = 'Vec::new';
    }
    states.push(binding);
  }

  constantEnumListState(initial, typeArgument, context) {
    const isArrayType = typeArgument !== undefined && ts.isArrayTypeNode(typeArgument);
    const isName = ts.isIdentifier(initial);
    if (!isArrayType || !isName) {
      return null;
    }
    const enumType = this.declaredEnum(typeArgument.elementType);
    if (enumType === null) {
      return null;
    }
    const item = this.expression(initial, context);
    const isConstantList = item.type === `array:enum:${enumType.name}`;
    if (!isConstantList) {
      return null;
    }
    return { enumType, item };
  }

  emptyEnumListType(initial, typeArgument) {
    const isEmpty = ts.isArrayLiteralExpression(initial) && initial.elements.length === 0;
    const isArrayType = typeArgument !== undefined && ts.isArrayTypeNode(typeArgument);
    if (!isEmpty || !isArrayType) {
      return null;
    }
    return this.declaredEnum(typeArgument.elementType);
  }

  setsFromValue(name) {
    let found = false;
    const visit = (node) => {
      if (isSetterHandedToEvent(node, name)) {
        found = true;
      }
      const isCall = ts.isCallExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === name;
      if (isCall) {
        const [argument] = node.arguments;
        const isLiteral = argument !== undefined && isTextLiteral(unwrap(argument));
        if (!isLiteral) {
          found = true;
        }
      }
      ts.forEachChild(node, visit);
    };
    visit(this.source);
    return found;
  }

  derived(declaration, context) {
    const name = declaration.name.text;
    const pick = this.viewPick(declaration.initializer, context);
    if (pick !== null) {
      context.scope.set(name, pick);
      return;
    }
    const rust = localName(name);
    const binding = { kind: 'derived', rust, readers: new Set() };
    const outer = this.derivingFrom;
    this.derivingFrom = binding;
    let item = null;
    try {
      item = this.expression(declaration.initializer, context);
    } finally {
      this.derivingFrom = outer;
    }
    const readsState = item.reads.length > 0;
    context.frame.taken.add(rust);
    if (!readsState) {
      const plainGlyph = this.glyphFunctionOf(declaration.initializer, context);
      context.scope.set(name, { kind: 'local', rust, type: item.type, isPosition: item.isPosition === true, glyphFunction: plainGlyph });
      context.frame.lines.push(`let ${rust} = ${item.code};`);
      return;
    }
    const order = context.frame.lines.length;
    const node = declaration.initializer;
    const glyphFunction = this.glyphFunctionOf(node, context);
    Object.assign(binding, { type: item.type, reads: item.reads, node, order, glyphFunction });
    binding.frame = context.frame;
    binding.isWhole = item.isWhole === true;
    binding.inRow = context.mode === 'list';
    context.scope.set(name, binding);
    if (this.isLeptos) {
      context.frame.lines.push(`let ${rust} = move || ${item.code};`);
      return;
    }
    context.frame.lines.push(`let ${rust} = ${item.code};`);
  }

  declareHandler(statement, scope) {
    const name = statement.name.text;
    const rust = localName(name);
    const params = [];
    let skipsNullGuard = false;
    for (const parameter of statement.parameters) {
      if (!ts.isIdentifier(parameter.name)) {
        skip(`handler ${name} takes a pattern`);
      }
      const isChange = isChangeEventType(parameter.type);
      if (isChange) {
        params.push({ name: parameter.name.text, rust: 'value', type: 'String', spelled: 'String', isChange: true });
        continue;
      }
      const isKey = isKeyboardEventType(parameter.type);
      if (isKey) {
        const spelled = this.keyboardEventType();
        params.push({ name: parameter.name.text, rust: localName(parameter.name.text), type: KEYBOARD_EVENT, spelled });
        continue;
      }
      const isClick = isMouseEventType(parameter.type);
      if (isClick) {
        const spelled = this.mouseEventType();
        params.push({ name: parameter.name.text, rust: localName(parameter.name.text), type: MOUSE_EVENT, spelled });
        continue;
      }
      const isPointer = isPointerEventType(parameter.type);
      if (isPointer) {
        const spelled = this.pointerEventType();
        params.push({ name: parameter.name.text, rust: localName(parameter.name.text), type: POINTER_EVENT, spelled });
        continue;
      }
      const isSubmit = isSubmitEventType(parameter.type);
      if (isSubmit) {
        const spelled = this.submitEventType();
        params.push({ name: parameter.name.text, rust: localName(parameter.name.text), type: SUBMIT_EVENT, spelled });
        continue;
      }
      const isUnknown = parameter.type !== undefined && parameter.type.kind === K.UnknownKeyword;
      if (isUnknown) {
        params.push({ name: parameter.name.text, rust: localName(parameter.name.text), type: 'String', spelled: 'String' });
        continue;
      }
      const isTextList = parameter.type !== undefined && isTextArrayType(parameter.type);
      const isUnknownList = parameter.type !== undefined && ts.isArrayTypeNode(parameter.type) && parameter.type.elementType.kind === K.UnknownKeyword;
      if (isTextList || isUnknownList) {
        params.push({ name: parameter.name.text, rust: localName(parameter.name.text), type: 'vec:String', spelled: 'Vec<String>' });
        continue;
      }
      const guarded = nullGuardedType(statement, parameter);
      if (guarded !== null) {
        const typed = this.typeOf(guarded, `parameter ${parameter.name.text}`);
        params.push({ name: parameter.name.text, rust: localName(parameter.name.text), type: typed.type, spelled: typed.rust });
        skipsNullGuard = true;
        continue;
      }
      const typed = this.typeOf(parameter.type, `parameter ${parameter.name.text}`);
      const isIndex = typed.type === 'i32' && this.isIndexParameter(statement, parameter.name.text, 0, scope);
      if (isIndex) {
        params.push({ name: parameter.name.text, rust: localName(parameter.name.text), type: 'usize', spelled: 'usize' });
        continue;
      }
      params.push({ name: parameter.name.text, rust: localName(parameter.name.text), type: typed.type, spelled: typed.rust });
    }
    const binding = { kind: 'handler', rust, node: statement, params, asEvent: false, calls: 0, mutates: false };
    binding.skipsNullGuard = skipsNullGuard;
    scope.set(name, binding);
    return binding;
  }

  stateObjectOf(node, structName, context) {
    if (!ts.isObjectLiteralExpression(node)) {
      return null;
    }
    const spreads = node.properties.filter((property) => ts.isSpreadAssignment(property));
    let base = null;
    let name = structName;
    const hasSpread = spreads.length > 0;
    if (hasSpread) {
      const isFirst = spreads.length === 1 && ts.isSpreadAssignment(node.properties[0]);
      if (!isFirst) {
        return null;
      }
      base = this.expression(spreads[0].expression, context);
      const isState = base.type.startsWith('state:');
      if (!isState) {
        return null;
      }
      name = base.type.slice('state:'.length);
    }
    if (name === null) {
      return null;
    }
    const fields = this.structs.get(name);
    const parts = [];
    const reads = [];
    const written = new Set();
    for (const property of node.properties) {
      if (ts.isSpreadAssignment(property)) {
        continue;
      }
      let key = null;
      let valueNode = null;
      if (ts.isPropertyAssignment(property) && ts.isIdentifier(property.name)) {
        key = property.name.text;
        valueNode = property.initializer;
      }
      if (ts.isShorthandPropertyAssignment(property)) {
        key = property.name.text;
        valueNode = property.name;
      }
      if (key === null) {
        skip(`state ${name} written with ${kindName(property)}`);
      }
      const field = fields.get(key);
      if (field === undefined) {
        skip(`${name} has no field ${key}`);
      }
      const item = this.stateFieldValue(field.type, valueNode, `${name}.${key}`, context);
      reads.push(...item.reads);
      written.add(key);
      const isShorthand = item.code === field.rust;
      if (isShorthand) {
        parts.push(field.rust);
        continue;
      }
      parts.push(`${field.rust}: ${item.code}`);
    }
    if (base === null) {
      for (const [key, field] of fields) {
        const isWritten = written.has(key);
        const isOptional = field.type.startsWith('option:');
        if (isWritten) {
          continue;
        }
        if (!isOptional) {
          skip(`${name} written without ${key}`);
        }
        parts.push(`${field.rust}: None`);
      }
      return value(`${name} { ${parts.join(', ')} }`, `state:${name}`, 9, [...new Set(reads)]);
    }
    reads.push(...base.reads);
    const rest = this.convert(base, base.type, `${name}'s spread`);
    const isWhole = parts.length === 0;
    if (isWhole) {
      return value(rest, base.type, 9, [...new Set(reads)]);
    }
    return value(`${name} { ${parts.join(', ')}, ..${rest} }`, base.type, 9, [...new Set(reads)]);
  }

  stateFieldValue(type, node, owner, context) {
    const inner = unwrap(node);
    const isEnumText = type.startsWith('enum:') && (ts.isStringLiteral(inner) || ts.isNoSubstitutionTemplateLiteral(inner));
    if (isEnumText) {
      return value(this.enumValue(type, inner, owner), type, 9, []);
    }
    const isAbsent = type.startsWith('option:') && isAbsentLiteral(inner);
    if (isAbsent) {
      return value('None', type, 9, []);
    }
    const isEnumTexts = isEnumListType(type) && ts.isArrayLiteralExpression(inner);
    if (isEnumTexts) {
      const entryType = listEntryType(type);
      const variants = inner.elements.map((element) => this.enumValue(entryType, unwrap(element), owner));
      return value(`vec![${variants.join(', ')}]`, type, 9, []);
    }
    const item = this.expression(inner, context);
    const isEmptyText = item.code === '""' && type === 'String';
    if (isEmptyText) {
      return value('String::new()', type, 9, []);
    }
    const code = this.convert(item, type, owner);
    return value(code, type, 9, item.reads);
  }

  actionSwitch(statement, context, isTail) {
    const subject = unwrap(statement.expression);
    const isTagRead = ts.isPropertyAccessExpression(subject) && subject.name.text === 'type' && ts.isIdentifier(subject.expression);
    if (!isTagRead) {
      skip('switch on something else than an action type');
    }
    const actionName = subject.expression.text;
    const binding = context.scope.get(actionName);
    const isAction = binding !== undefined && String(binding.type).startsWith('action:');
    if (!isAction) {
      skip(`switch on ${actionName}.type, which is no action`);
    }
    if (!isTail) {
      skip('switch on an action before the end of its function');
    }
    const enumName = binding.type.slice('action:'.length);
    const variants = this.actionVariants(enumName);
    const lines = [`match ${binding.rust} {`];
    let labels = [];
    for (const clause of statement.caseBlock.clauses) {
      if (ts.isDefaultClause(clause)) {
        labels.push(null);
      } else {
        const label = unwrap(clause.expression);
        const isText = ts.isStringLiteral(label) || ts.isNoSubstitutionTemplateLiteral(label);
        if (!isText) {
          skip('case of something else than an action type');
        }
        labels.push(label.text);
      }
      const isGrouped = clause.statements.length === 0;
      if (isGrouped) {
        continue;
      }
      const returned = soleReturnOf(clause.statements);
      if (returned === null) {
        skip('case of an action that does more than return');
      }
      const read = actionFieldsRead(returned, actionName);
      const scope = new Scope(context.scope);
      const patterns = [];
      for (const text of labels) {
        if (text === null) {
          patterns.push('_');
          continue;
        }
        const variant = variants.get(text);
        if (variant === undefined) {
          skip(`${enumName} has no type '${text}'`);
        }
        patterns.push(this.actionPattern(enumName, variant, read, labels.length));
      }
      const fields = new Map();
      for (const key of read) {
        const variant = variants.get(labels[0]);
        const field = variant?.fields.get(key);
        if (field === undefined) {
          skip(`${actionName}.${key} read where the action has no such field`);
        }
        fields.set(key, field);
      }
      scope.set(actionName, { kind: 'action-variant', fields });
      const caseContext = { ...context, scope };
      const [marker] = this.returnStatement(returned, caseContext, true);
      lines.push(`    ${patterns.join(' | ')} => ${marker},`);
      labels = [];
    }
    lines.push('}');
    return lines;
  }

  actionVariants(enumName) {
    const known = this.actionEnums.get(enumName);
    if (known === undefined) {
      skip(`the actions ${enumName} are not written`);
    }
    const module = this.actionModules.get(enumName);
    if (module !== undefined) {
      this.useItem(module, enumName);
    }
    return known.variants;
  }

  actionPattern(enumName, variant, read, labelCount) {
    const hasFields = variant.fields.size > 0;
    if (!hasFields) {
      return `${enumName}::${variant.variant}`;
    }
    const isShared = labelCount > 1;
    if (isShared && read.size > 0) {
      skip('several action types sharing a case read their fields');
    }
    const bound = [...variant.fields.entries()].filter(([key]) => read.has(key)).map(([, field]) => field.rust);
    const leavesOut = bound.length < variant.fields.size;
    if (leavesOut) {
      bound.push('..');
    }
    return `${enumName}::${variant.variant} { ${bound.join(', ')} }`;
  }

  stateField(binding, name) {
    const structName = binding.type.slice('state:'.length);
    const fields = this.structs.get(structName);
    const field = fields?.get(name);
    if (field === undefined) {
      skip(`${structName} has no field ${name}`);
    }
    const read = value(`${binding.rust}.${field.rust}`, field.type, 9, binding.reads ?? []);
    read.isPlace = true;
    return read;
  }

  keyEventField(binding, name) {
    const isShift = name === 'shiftKey';
    if (isShift) {
      return this.shiftKeyField(binding);
    }
    if (name !== 'key') {
      skip(`${binding.rust}.${name} on a key press`);
    }
    if (this.isLeptos) {
      return value(`${binding.rust}.key()`, 'String', 9, []);
    }
    return value(`${binding.rust}.key().to_string()`, 'String', 9, []);
  }

  shiftKeyField(binding) {
    if (this.isLeptos) {
      return value(`${binding.rust}.shift_key()`, 'bool', 9, []);
    }
    return value(`${binding.rust}.modifiers().shift()`, 'bool', 9, []);
  }

  isIndexParameter(statement, name, depth, scope = null) {
    const isTooDeep = depth > 3;
    if (isTooDeep) {
      return false;
    }
    let picks = false;
    for (const use of refUses(statement.body, name)) {
      const parent = use.parent;
      const isIndex = ts.isElementAccessExpression(parent) && parent.argumentExpression === use;
      if (isIndex) {
        picks = true;
        continue;
      }
      const isArgument = ts.isCallExpression(parent) && parent.arguments.includes(use);
      if (!isArgument) {
        return false;
      }
      const setter = this.setterOfCallee(parent.expression, scope);
      const setsPlace = setter !== null && setter.state.type === 'usize';
      if (setsPlace) {
        picks = true;
        continue;
      }
      const position = parent.arguments.indexOf(use);
      const callee = this.componentFunctionOf(statement, parent.expression);
      if (callee === null) {
        continue;
      }
      const calleeParameter = callee.parameters[position];
      const isNamedParameter = calleeParameter !== undefined && ts.isIdentifier(calleeParameter.name);
      const goesToIndex = isNamedParameter && this.isIndexParameter(callee, calleeParameter.name.text, depth + 1);
      if (goesToIndex) {
        picks = true;
      }
    }
    return picks;
  }

  setterOfCallee(callee, scope) {
    const isName = scope !== null && ts.isIdentifier(callee);
    if (!isName) {
      return null;
    }
    const binding = scope.get(callee.text);
    const isSetter = binding !== undefined && binding.kind === 'setter';
    if (!isSetter) {
      return null;
    }
    return binding;
  }

  componentFunctionOf(statement, callee) {
    if (!ts.isIdentifier(callee)) {
      return null;
    }
    const siblings = statement.parent.statements ?? [];
    for (const sibling of siblings) {
      const isNamed = ts.isFunctionDeclaration(sibling) && sibling.name?.text === callee.text;
      if (isNamed) {
        return sibling;
      }
    }
    return null;
  }

  keyboardEventType() {
    if (this.isLeptos) {
      return 'leptos::ev::KeyboardEvent';
    }
    return 'KeyboardEvent';
  }

  submitEventType() {
    if (this.isLeptos) {
      return 'leptos::ev::SubmitEvent';
    }
    return 'FormEvent';
  }

  pointerEventType() {
    if (this.isLeptos) {
      return 'leptos::ev::PointerEvent';
    }
    return 'Event<PointerData>';
  }

  pointerEventField(binding, name) {
    if (name !== 'pointerType') {
      skip(`${binding.rust}.${name} on a pointer event`);
    }
    if (this.isLeptos) {
      return value(`${binding.rust}.pointer_type()`, 'String', 9, []);
    }
    return value(`${binding.rust}.data().pointer_type()`, 'String', 9, []);
  }

  mouseEventType() {
    if (this.isLeptos) {
      return 'leptos::ev::MouseEvent';
    }
    return 'Event<MouseData>';
  }

  markHandlerUses(body, scope) {
    const visit = (node) => {
      if (ts.isJsxAttribute(node) && node.initializer !== undefined && ts.isJsxExpression(node.initializer)) {
        const expression = node.initializer.expression;
        const isName = expression !== undefined && ts.isIdentifier(expression);
        if (isName) {
          const binding = scope.get(expression.text);
          const isHandler = binding !== undefined && binding.kind === 'handler';
          if (isHandler) {
            binding.asEvent = true;
          }
          const eventType = this.eventValueType(node, scope);
          const isEnumFromText = isHandler && eventType === 'String' && isEnumHandler(binding);
          const givesText = eventType === 'String' || eventType === 'option:String';
          const isNumberFromText = isHandler && givesText && isNumberHandler(binding);
          const isWrapped = isEnumFromText || isNumberFromText;
          if (isWrapped) {
            binding.wrappedCalls = (binding.wrappedCalls ?? 0) + 1;
          }
        }
      }
      if (ts.isCallExpression(node) && ts.isIdentifier(node.expression)) {
        const binding = scope.get(node.expression.text);
        const isHandler = binding !== undefined && binding.kind === 'handler';
        if (isHandler) {
          binding.calls += 1;
        }
      }
      const delayed = delayedHandlerName(node);
      if (delayed !== null) {
        const binding = scope.get(delayed);
        const isHandler = binding !== undefined && binding.kind === 'handler';
        if (isHandler) {
          binding.calls += 1;
          binding.delayedCalls = (binding.delayedCalls ?? 0) + 1;
        }
      }
      ts.forEachChild(node, visit);
    };
    ts.forEachChild(body, visit);
  }

  eventValueType(attribute, scope) {
    const opening = attribute.parent.parent;
    const isNamedTag = ts.isIdentifier(opening.tagName);
    if (!isNamedTag) {
      return undefined;
    }
    const part = scope.get(opening.tagName.text);
    const isPart = part !== undefined && part.kind === 'component' && part.props !== undefined;
    if (!isPart) {
      return undefined;
    }
    const prop = part.props[attribute.name.getText(this.source)];
    const isEvent = prop !== undefined && prop.kind === 'event';
    if (!isEvent) {
      return undefined;
    }
    return prop.value;
  }

  handlerLines(handlers, context) {
    const ordered = this.orderHandlers(handlers);
    const lines = [];
    for (const handler of ordered) {
      const isBoth = handler.asEvent && handler.calls > 0;
      const isBothWithParams = isBoth && handler.params.length > 1;
      if (isBothWithParams) {
        skip(`handler ${handler.rust} is both called and handed to an event`);
      }
      const isUnused = !handler.asEvent && handler.calls === 0;
      if (isUnused) {
        skip(`handler ${handler.rust} is never used`);
      }
      const hasParams = handler.params.length > 0;
      const hasOneParam = handler.params.length === 1;
      const readsEvent = handler.asEvent && hasParams && !hasOneParam;
      if (readsEvent) {
        skip(`handler ${handler.rust} reads its event`);
      }
      const scope = new Scope(context.scope);
      for (const param of handler.params) {
        if (param.isChange) {
          scope.set(param.name, { kind: 'change-event', rust: param.rust });
          continue;
        }
        scope.set(param.name, { kind: 'local', rust: param.rust, type: param.type });
      }
      const handlerContext = { scope, mode: 'handler', frame: context.frame, returns: undefined };
      let body = null;
      let statements = handler.node.body.statements;
      if (handler.skipsNullGuard) {
        statements = statements.slice(1);
      }
      if (isAsyncFunction(handler.node)) {
        body = this.clipboardHandlerBody(statements, handlerContext);
      } else {
        body = this.block(statements, handlerContext, 1);
      }
      handler.mutates = body.some((line) => /\.(set|update|toggle|with_mut)\(/.test(line)) || this.callsMutating(body, ordered);
      const isCalled = handler.calls > 0;
      let paramText = '_';
      if (isCalled) {
        paramText = '';
      }
      if (hasParams) {
        const params = handler.params.map((param) => `${param.rust}: ${param.spelled}`);
        paramText = params.join(', ');
      }
      const wrappedCalls = handler.wrappedCalls ?? 0;
      const directCalls = handler.calls - (handler.delayedCalls ?? 0) + wrappedCalls;
      const isCalledHere = directCalls > 0;
      const isDioxusCall = !this.isLeptos && isCalledHere;
      const isMutable = isDioxusCall && handler.mutates;
      let binding = `let ${handler.rust}`;
      if (isMutable) {
        binding = `let mut ${handler.rust}`;
      }
      context.frame.taken.add(handler.rust);
      const isOneLine = body.length === 1;
      if (isOneLine) {
        const line = body[0].trim().replace(/;$/, '');
        lines.push(`${binding} = move |${paramText}| ${line};`);
        continue;
      }
      lines.push(`${binding} = move |${paramText}| {`);
      lines.push(...body);
      lines.push('};');
    }
    return lines;
  }

  callsMutating(body, handlers) {
    for (const other of handlers) {
      if (!other.mutates) {
        continue;
      }
      const pattern = new RegExp(`\\b${other.rust}\\(`);
      const callsIt = body.some((line) => pattern.test(line));
      if (callsIt) {
        return true;
      }
    }
    return false;
  }

  orderHandlers(handlers) {
    const ordered = [];
    const placed = new Set();
    const visiting = new Set();
    const byName = new Map(handlers.map((handler) => [handler.node.name.text, handler]));
    const place = (handler) => {
      if (placed.has(handler)) {
        return;
      }
      if (visiting.has(handler)) {
        skip('handlers that call each other');
      }
      visiting.add(handler);
      const visit = (node) => {
        const isCall = ts.isCallExpression(node) && ts.isIdentifier(node.expression);
        if (isCall) {
          const callee = byName.get(node.expression.text);
          if (callee !== undefined) {
            place(callee);
          }
        }
        ts.forEachChild(node, visit);
      };
      ts.forEachChild(handler.node.body, visit);
      visiting.delete(handler);
      placed.add(handler);
      ordered.push(handler);
    };
    for (const handler of handlers) {
      place(handler);
    }
    return ordered;
  }

  jsxRoot(node, context) {
    const inner = unwrap(node);
    const nodes = this.jsxNode(inner, context);
    if (nodes.length === 0) {
      skip('the component returns no node');
    }
    if (nodes.length > 1) {
      return { type: 'fragment', nodes };
    }
    return nodes[0];
  }

  jsxNode(node, context) {
    if (ts.isJsxFragment(node)) {
      return this.jsxChildren(node.children, context);
    }
    if (ts.isJsxElement(node)) {
      return [this.jsxElement(node.openingElement, node.children, context)];
    }
    if (ts.isJsxSelfClosingElement(node)) {
      return [this.jsxElement(node, [], context)];
    }
    skip(`JSX ${kindName(node)}`);
  }

  jsxChildren(children, context) {
    const nodes = [];
    for (const child of children) {
      if (ts.isJsxText(child)) {
        const text = jsxText(child.text);
        if (text !== '') {
          nodes.push({ type: 'text', text });
        }
        continue;
      }
      if (ts.isJsxExpression(child)) {
        if (child.expression === undefined) {
          continue;
        }
        nodes.push(...this.jsxExpressionChild(child.expression, context));
        continue;
      }
      nodes.push(...this.jsxNode(child, context));
    }
    return nodes;
  }

  jsxExpressionChild(expression, context) {
    const inner = unwrap(expression);
    if (isJsx(inner)) {
      return this.jsxNode(inner, context);
    }
    const glyphView = this.glyphView(inner, context);
    if (glyphView !== null) {
      return [glyphView];
    }
    const isAnd = ts.isBinaryExpression(inner) && inner.operatorToken.kind === K.AmpersandAmpersandToken;
    const drawsWhen = isAnd && isJsx(inner.right);
    if (drawsWhen) {
      return [this.optionalNode(unwrap(inner.left), unwrap(inner.right), context)];
    }
    const writesWhen = isAnd && isTextLiteral(unwrap(inner.right));
    if (writesWhen) {
      return [this.textWhen(unwrap(inner.left), unwrap(inner.right), context)];
    }
    const isMap =
      ts.isCallExpression(inner) && ts.isPropertyAccessExpression(inner.expression) && inner.expression.name.text === 'map';
    if (isMap) {
      return [this.list(inner, context)];
    }
    if (ts.isIdentifier(inner)) {
      const binding = context.scope.get(inner.text);
      const isChildrenProp = binding !== undefined && binding.kind === 'children-prop';
      if (isChildrenProp) {
        return [{ type: 'children' }];
      }
      const isSlotProp = binding !== undefined && binding.kind === 'slot-prop';
      if (isSlotProp) {
        return [{ type: 'slot', rust: binding.rust }];
      }
    }
    let item = this.expression(inner, context);
    const isViewFunction = item.type === 'fn() -> AnyView' || item.type === 'fn() -> Element';
    if (isViewFunction) {
      return [{ type: 'view-call', code: `(${item.code})()` }];
    }
    const isEnum = item.type.startsWith('enum:');
    if (isEnum) {
      item = this.enumText(item);
    }
    const isPrintable = isText(item.type) || isNumber(item.type) || item.type === 'char';
    if (!isPrintable) {
      skip(`JSX child of type ${item.type}`);
    }
    const callsEmptyText = callsEmptyTextFunction(inner, context.scope);
    const readsEmptyText = readsEmptyTextField(inner, this.source);
    const mayBeEmpty = this.isLeptos && item.type === 'str' && (callsEmptyText || readsEmptyText);
    if (mayBeEmpty) {
      item = this.shownText(item);
    }
    return [{ type: 'value', value: item }];
  }

  shownText(item) {
    const lines = [
      "fn shown_text(text: &'static str) -> Option<&'static str> {",
      '    if text.is_empty() {',
      '        return None;',
      '    }',
      '    Some(text)',
      '}',
    ];
    this.addHelper('shown_text', lines.join('\n'));
    return value(`shown_text(${item.code})`, 'str', 9, item.reads);
  }

  textWhen(left, right, context) {
    const test = this.expression(left, context);
    if (test.type !== 'bool') {
      skip(`&& between ${test.type} and str`);
    }
    let lines = [
      "fn text_when(is_shown: bool, text: &'static str) -> &'static str {",
      '    if is_shown {',
      '        return text;',
      '    }',
      '    ""',
      '}',
    ];
    if (this.isLeptos) {
      lines = [
        "fn text_when(is_shown: bool, text: &'static str) -> Option<&'static str> {",
        '    if is_shown {',
        '        return Some(text);',
        '    }',
        '    None',
        '}',
      ];
    }
    this.addHelper('text_when', lines.join('\n'));
    const code = `text_when(${test.code}, ${rustString(right.text)})`;
    return { type: 'value', value: value(code, 'str', 9, test.reads) };
  }

  optionalNode(left, right, context) {
    const unionTest = this.unionTest(unwrap(left), context);
    if (unionTest !== null) {
      return this.memberNode(unionTest, right, context);
    }
    const test = this.expression(left, context);
    const isBool = test.type === 'bool';
    if (isBool) {
      return this.whenNode(test, right, context);
    }
    const isOptionalFlag = test.type === 'option:bool';
    if (isOptionalFlag) {
      const precedence = PRECEDENCE['=='];
      const isTrue = value(`${this.parenthesised(test, precedence + 1)} == Some(true)`, 'bool', precedence, test.reads);
      return this.whenNode(isTrue, right, context);
    }
    const isOption = test.type.startsWith('option:');
    if (!isOption) {
      skip(`&& on a ${test.type}`);
    }
    const followsState = test.reads.length > 0;
    if (followsState) {
      skip('&& on an optional value that follows state');
    }
    let base = left.getText(this.source);
    if (ts.isPropertyAccessExpression(left)) {
      base = left.name.text;
    }
    const local = localName(base);
    const binding = { kind: 'local', rust: local, type: test.type.slice('option:'.length) };
    const narrowed = new Map(context.narrowed ?? []);
    const text = left.getText(this.source);
    narrowed.set(text, binding);
    const innerContext = { ...context, narrowed };
    const nodes = this.jsxNode(right, innerContext);
    return { type: 'option', test, local, nodes };
  }

  memberNode(unionTest, right, context) {
    const { name, call, struct } = unionTest;
    const followsState = call.reads.length > 0;
    if (followsState) {
      skip('a test of a union member that follows state');
    }
    const local = localName(name);
    const binding = { kind: 'item', rust: local, struct };
    const narrowed = new Map(context.narrowed ?? []);
    narrowed.set(name, binding);
    const innerContext = { ...context, narrowed };
    const nodes = this.jsxNode(right, innerContext);
    const [drawn] = nodes;
    let hoist = 'view';
    if (drawn.rust !== undefined) {
      hoist = snake(drawn.rust);
    }
    if (drawn.tag !== undefined) {
      hoist = drawn.tag;
    }
    return { type: 'option', test: call, local, nodes, hoist };
  }

  whenNode(test, right, context) {
    const followsState = test.reads.length > 0;
    const isInRow = context.mode === 'list';
    if (followsState && isInRow) {
      skip('&& on a bool that follows state');
    }
    const nodes = this.jsxNode(right, context);
    const isLazy = context.inContext === true;
    return { type: 'when', test, nodes, isLazy, followsState };
  }

  tagName(node) {
    const tag = node.tagName;
    if (ts.isIdentifier(tag)) {
      return tag.text;
    }
    skip(`JSX tag ${tag.getText(this.source)}`);
  }

  jsxElement(opening, children, context) {
    const isMemberTag = ts.isPropertyAccessExpression(opening.tagName);
    if (isMemberTag) {
      const isMotionTag = this.isMotionTag(opening, context);
      if (isMotionTag) {
        skip('motion element outside AnimatePresence');
      }
      const namespacePart = this.namespacePart(opening.tagName, context);
      if (namespacePart !== null) {
        return this.part(namespacePart, opening.attributes, children, context);
      }
      return this.memberIcon(opening, children, context);
    }
    const tag = this.tagName(opening);
    const isIntrinsic = /^[a-z]/.test(tag);
    if (isIntrinsic) {
      return this.intrinsic(tag, opening.attributes, children, context);
    }
    const binding = context.scope.get(tag);
    if (binding === undefined) {
      skip(`unknown component ${tag}`);
    }
    if (binding.kind === 'icon') {
      return this.icon(binding.rust, opening.attributes, children, context);
    }
    if (binding.kind === 'local' && binding.type === 'Icon') {
      return this.dynamicIcon(binding, opening.attributes, children, context);
    }
    if (binding.kind === 'field' && binding.type === 'Icon') {
      return this.dynamicIcon(binding, opening.attributes, children, context);
    }
    if (binding.kind === 'component') {
      return this.part(binding, opening.attributes, children, context);
    }
    if (binding.kind === 'animate-presence') {
      return this.animatePresence(opening, children, context);
    }
    if (binding.kind === 'fragment') {
      return this.keyedFragment(opening, children, context);
    }
    if (binding.kind === 'view-pick') {
      const hasAttributes = opening.attributes.properties.length > 0;
      const hasChildren = children.length > 0;
      if (hasAttributes || hasChildren) {
        skip(`${tag} drawn with props or children`);
      }
      return { type: 'view-call', code: binding.code };
    }
    skip(`JSX tag ${tag} (${binding.kind})`);
  }

  keyedFragment(opening, children, context) {
    let key = null;
    for (const { name, initializer } of this.attributesOf(opening.attributes)) {
      if (name !== 'key') {
        skip(`Fragment with the prop ${name}`);
      }
      key = this.keyValue(initializer, context);
    }
    const nodes = this.jsxChildren(children, context);
    return { type: 'fragment', nodes, key };
  }

  isMotionTag(opening, context) {
    const tag = opening.tagName;
    const isMember = ts.isPropertyAccessExpression(tag) && ts.isIdentifier(tag.expression);
    if (!isMember) {
      return false;
    }
    const binding = context.scope.get(tag.expression.text);
    return binding !== undefined && binding.kind === 'motion';
  }

  presenceLookOf(name, initializer, context) {
    const isLook = name === 'initial' || name === 'animate' || name === 'exit';
    const expression = initializer?.expression;
    const isAccess = isLook && expression !== undefined && ts.isPropertyAccessExpression(expression);
    if (!isAccess) {
      return null;
    }
    const isSameLook = expression.name.text === name;
    if (!isSameLook) {
      return null;
    }
    const owner = this.expression(expression.expression, context);
    if (owner.type !== 'PresenceMotion') {
      return null;
    }
    return owner;
  }

  holdsMotionNode(node, context) {
    if (this.isMotionNode(node, context)) {
      return true;
    }
    let found = false;
    ts.forEachChild(node, (child) => {
      if (this.holdsMotionNode(child, context)) {
        found = true;
      }
    });
    return found;
  }

  isMotionNode(node, context) {
    let opening = null;
    if (ts.isJsxElement(node)) {
      opening = node.openingElement;
    }
    if (ts.isJsxSelfClosingElement(node)) {
      opening = node;
    }
    if (opening === null) {
      return false;
    }
    const isMember = ts.isPropertyAccessExpression(opening.tagName);
    if (!isMember) {
      return false;
    }
    return this.isMotionTag(opening, context);
  }

  animatePresence(opening, children, context) {
    let mode = null;
    let startsAtRest = false;
    for (const { name, initializer } of this.attributesOf(opening.attributes)) {
      if (name === 'initial') {
        const expression = initializer?.expression;
        const isFalse = expression !== undefined && expression.kind === K.FalseKeyword;
        if (!isFalse) {
          skip('AnimatePresence with another initial');
        }
        startsAtRest = true;
        continue;
      }
      if (name === 'mode') {
        const isText = initializer !== undefined && ts.isStringLiteral(initializer);
        if (!isText) {
          skip('AnimatePresence whose mode is not a text');
        }
        mode = initializer.text;
        continue;
      }
      skip(`AnimatePresence with ${name}`);
    }
    const isSwap = mode !== null;
    const playsFirstChildren = !startsAtRest && isSwap;
    if (playsFirstChildren) {
      skip('AnimatePresence that plays its first children in');
    }
    const isInLoop = context.inLoop === true;
    const isInBody = context.mode === 'render';
    if (isInLoop || !isInBody) {
      skip('AnimatePresence outside the component body');
    }
    const meaningful = children.filter((child) => !isBlankText(child));
    if (meaningful.length !== 1) {
      skip('AnimatePresence around several children');
    }
    const [child] = meaningful;
    if (mode === null) {
      return this.presence(child, context);
    }
    if (mode === 'popLayout') {
      return this.swap(child, context);
    }
    skip(`AnimatePresence mode ${mode}`);
  }

  presence(child, context) {
    if (!ts.isJsxExpression(child)) {
      skip('AnimatePresence around an element shown always');
    }
    const expression = child.expression;
    if (expression === undefined) {
      skip('AnimatePresence around an element shown always');
    }
    const inner = unwrap(expression);
    const isAnd = ts.isBinaryExpression(inner) && inner.operatorToken.kind === K.AmpersandAmpersandToken;
    if (!isAnd) {
      skip('AnimatePresence around something else than a condition');
    }
    const drawn = unwrap(inner.right);
    const isPlainElement = isJsx(drawn) && !this.holdsMotionNode(drawn, context) && !holdsPart(drawn);
    if (isPlainElement) {
      return this.optionalNode(inner.left, unwrap(inner.right), context);
    }
    const test = this.expression(unwrap(inner.left), context);
    if (test.type !== 'bool') {
      skip(`AnimatePresence shown by a ${test.type}`);
    }
    const motionElement = this.motionElement(drawn, context, context);
    const element = motionElement.element;
    const name = context.frame.name('presence');
    this.useCrate('motion::use_presence');
    let line = `let ${name} = use_presence(${test.code}, ${motionElement.motion.code});`;
    if (this.isLeptos) {
      const shown = signalOf(test);
      const motion = signalOf(motionElement.motion);
      line = `let ${name} = use_presence(${shown}, ${motion});`;
    }
    context.frame.lines.push(line);
    return { type: 'presence', name, element };
  }

  swap(child, context) {
    const shown = this.swapCondition(child, context);
    let drawn = child;
    if (shown !== null) {
      drawn = shown.drawn;
    }
    const isElement = ts.isJsxElement(drawn) || ts.isJsxSelfClosingElement(drawn);
    if (!isElement) {
      skip('AnimatePresence popLayout around something else than a motion element');
    }
    let opening = drawn;
    if (ts.isJsxElement(drawn)) {
      opening = drawn.openingElement;
    }
    const keyExpression = this.swapKey(opening);
    const derivedKey = this.derivedSwapKey(keyExpression, context);
    const isDerivedKey = derivedKey !== null;
    let keyName = null;
    let keyGlyph = null;
    if (isDerivedKey) {
      keyName = derivedKey.stateName;
    }
    const isNameKey = !isDerivedKey && ts.isIdentifier(keyExpression);
    if (isNameKey) {
      keyName = keyExpression.text;
    }
    const isGlyphKey = !isDerivedKey && !isNameKey;
    if (isGlyphKey && keyExpression.name.text !== 'key') {
      skip('motion element keyed by something else than a name');
    }
    if (isGlyphKey) {
      keyName = keyExpression.expression.text;
      keyGlyph = glyphFunctionOfBinding(context.scope.get(keyName));
    }
    let keyItem = null;
    let keyType = null;
    if (isDerivedKey) {
      keyItem = this.identifier(keyName, context);
      keyType = derivedKey.type;
    } else {
      keyItem = this.expression(keyExpression, context);
      keyType = keyItem.type;
    }
    const isTextKey = keyType === 'str' || keyType === 'String';
    const isIndexKey = keyType === 'usize';
    const isEnumKey = keyType.startsWith('enum:');
    const isCopyKey = isIndexKey || isEnumKey;
    if (!isTextKey && !isCopyKey) {
      skip(`motion element keyed by a ${keyType}`);
    }
    const itemName = localName(keyName);
    const rowScope = new Scope(this.scope);
    if (keyGlyph === null) {
      rowScope.set(keyName, { kind: 'local', rust: itemName, type: keyItem.type });
    } else {
      rowScope.set(keyName, { kind: 'glyph-row', rust: itemName, glyphFunction: keyGlyph });
    }
    this.bindSwapDerived(keyName, rowScope, context);
    const rowFrame = new Frame([itemName, 'presence', 'motion']);
    const rowContext = { scope: rowScope, mode: 'list', frame: rowFrame, returns: undefined };
    const motionElement = this.motionElement(drawn, context, rowContext);
    const name = context.frame.name('swap');
    let keyOf = 'String::clone';
    if (keyItem.type === 'str') {
      keyOf = `|${itemName}: &&'static str| *${itemName}`;
    }
    if (isCopyKey) {
      keyOf = `|${itemName}: &${rustType(keyItem.type)}| *${itemName}`;
    }
    if (isDerivedKey) {
      keyOf = derivedKey.keyOf;
    }
    if (isEnumKey) {
      this.deriveHash(keyType.slice('enum:'.length));
    }
    const motion = motionElement.motion;
    let motionCode = motion.code;
    if (shown !== null) {
      this.optionalSwapLines(name, shown.test, keyItem, keyOf, context);
    }
    const isAlwaysShown = shown === null;
    if (isAlwaysShown) {
      this.useCrate('motion::use_swap');
    }
    if (isAlwaysShown && this.isLeptos) {
      const value = signalOf(keyItem);
      context.frame.lines.push(`let ${name} = use_swap(${value}, ${keyOf});`);
    }
    if (isAlwaysShown && !this.isLeptos) {
      context.frame.lines.push(`let ${name} = use_swap(&${keyItem.code}, ${keyOf});`);
    }
    if (this.isLeptos) {
      motionCode = context.frame.hoist(`${name}_motion`, signalOf(motion));
    } else {
      const rows = context.frame.hoist(`${name}_rows`, `${name}.rows()`);
      let keyText = 'row.key';
      if (isEnumKey) {
        keyText = this.enumText(value('row.key', keyType)).code;
      }
      return { type: 'swap', name, rows, keyText, keyType, itemName, itemType: keyItem.type, motion: motionCode, element: motionElement.element, frame: rowFrame };
    }
    return { type: 'swap', name, keyType, itemName, itemType: keyItem.type, motion: motionCode, element: motionElement.element, frame: rowFrame };
  }

  swapCondition(child, context) {
    if (!ts.isJsxExpression(child)) {
      return null;
    }
    const expression = child.expression;
    if (expression === undefined) {
      skip('AnimatePresence popLayout around an empty expression');
    }
    const inner = unwrap(expression);
    const isAnd = ts.isBinaryExpression(inner) && inner.operatorToken.kind === K.AmpersandAmpersandToken;
    if (!isAnd) {
      skip('AnimatePresence popLayout around something else than a condition');
    }
    const test = this.expression(unwrap(inner.left), context);
    if (test.type !== 'bool') {
      skip(`AnimatePresence popLayout shown by a ${test.type}`);
    }
    const drawn = unwrap(inner.right);
    return { test, drawn };
  }

  optionalSwapLines(name, test, keyItem, keyOf, context) {
    this.useCrate('motion::use_presence_list');
    this.useCrate('motion::PresenceMode');
    const items = context.frame.name(`${name}_items`);
    if (this.isLeptos) {
      const derive = [
        `let ${items} = Signal::derive(move || {`,
        `    if ${test.code} {`,
        `        return vec![${keyItem.code}];`,
        '    }',
        '    Vec::new()',
        '});',
      ];
      context.frame.lines.push(derive.join('\n'));
      context.frame.lines.push(`let ${name} = use_presence_list(${items}, ${keyOf}, PresenceMode::PopLayout);`);
      return;
    }
    const collect = [
      `let mut ${items} = Vec::new();`,
      `if ${test.code} {`,
      `    ${items}.push(${keyItem.code});`,
      '}',
    ];
    context.frame.lines.push(collect.join('\n'));
    context.frame.lines.push(`let ${name} = use_presence_list(&${items}, ${keyOf}, PresenceMode::PopLayout);`);
  }

  derivedSwapKey(keyExpression, context) {
    const isField = ts.isPropertyAccessExpression(keyExpression) && ts.isIdentifier(keyExpression.expression);
    if (!isField) {
      return null;
    }
    const isGlyphKey = keyExpression.name.text === 'key';
    if (isGlyphKey) {
      return null;
    }
    const binding = context.scope.get(keyExpression.expression.text);
    const isDerived = binding?.kind === 'derived';
    if (!isDerived) {
      return null;
    }
    if (binding.reads.length !== 1) {
      skip('motion element keyed by a value that reads more than one state');
    }
    const stateName = stateNameOf(binding.reads[0], context.scope);
    if (stateName === null) {
      skip('motion element keyed by a value that reads something else than a state');
    }
    const stateType = context.scope.get(stateName).type;
    const isCopyState = stateType === 'str' || stateType === 'usize' || stateType.startsWith('enum:');
    if (!isCopyState) {
      skip(`motion element keyed by a value of a ${stateType} state`);
    }
    const itemName = localName(stateName);
    const keyScope = new Scope(context.scope);
    keyScope.set(stateName, { kind: 'local', rust: itemName, type: stateType });
    this.bindSwapDerived(stateName, keyScope, context);
    const keyFrame = new Frame([itemName]);
    const keyContext = { scope: keyScope, mode: 'list', frame: keyFrame, returns: undefined };
    const key = this.expression(keyExpression, keyContext);
    const parameter = `|&${itemName}: &${rustType(stateType)}|`;
    let keyOf = `${parameter} ${key.code}`;
    const hasLines = keyFrame.lines.length > 0;
    if (hasLines) {
      const body = keyFrame.lines.map((line) => `    ${line}`);
      keyOf = [`${parameter} {`, ...body, `    ${key.code}`, '}'].join('\n');
    }
    return { stateName, type: key.type, keyOf };
  }

  deriveHash(name) {
    const plain = `#[derive(Clone, Copy, PartialEq, Eq)]\n`;
    const hashed = `#[derive(Clone, Copy, PartialEq, Eq, Hash)]\n`;
    for (const item of this.items) {
      const declares = typeof item.code === 'string' && item.code.includes(`enum ${name} {`);
      if (!declares) {
        continue;
      }
      if (item.code.includes(hashed)) {
        return;
      }
      if (!item.code.includes(plain)) {
        skip(`${name} keys rows but its derives are not the plain ones`);
      }
      item.code = item.code.replace(plain, hashed);
      return;
    }
    const isSibling = this.enumModules.has(name) && !this.enumOrigins.has(name);
    if (!isSibling) {
      skip(`${name} keys rows but the file does not declare it`);
    }
    if (!this.hashedEnums.has(name)) {
      throw new HashedEnum(name);
    }
  }

  bindSwapDerived(keyName, rowScope, context) {
    const keyBinding = context.scope.get(keyName);
    const isStateKey = keyBinding !== undefined && keyBinding.kind === 'state';
    if (!isStateKey) {
      return;
    }
    for (let scope = context.scope; scope !== null; scope = scope.parent) {
      for (const [name, binding] of scope.names) {
        const isDerived = binding?.kind === 'derived';
        const readsKeyOnly = isDerived && binding.reads.length === 1 && binding.reads[0] === keyBinding.rust;
        const isShadowed = rowScope.names.has(name);
        if (readsKeyOnly && !isShadowed) {
          rowScope.set(name, { kind: 'swap-derived', rust: binding.rust, node: binding.node, type: binding.type });
          this.swapDerivedSources.push({ binding, frame: context.frame });
        }
      }
    }
  }

  swapKey(opening) {
    for (const attribute of opening.attributes.properties) {
      const isKey = ts.isJsxAttribute(attribute) && attribute.name.getText(this.source) === 'key';
      if (!isKey) {
        continue;
      }
      const expression = attribute.initializer?.expression;
      const isName = expression !== undefined && ts.isIdentifier(expression);
      const isGlyphKey =
        expression !== undefined &&
        ts.isPropertyAccessExpression(expression) &&
        ts.isIdentifier(expression.expression) &&
        expression.name.text === 'key';
      const isField =
        expression !== undefined &&
        ts.isPropertyAccessExpression(expression) &&
        ts.isIdentifier(expression.expression);
      const isKnown = isName || isGlyphKey || isField;
      if (!isKnown) {
        skip('motion element keyed by something else than a name');
      }
      return expression;
    }
    skip('swapped motion element without a key');
  }

  motionElement(node, context, elementContext) {
    const isElement = ts.isJsxElement(node) || ts.isJsxSelfClosingElement(node);
    if (!isElement) {
      skip('AnimatePresence around something else than a motion element');
    }
    let opening = node;
    let children = [];
    if (ts.isJsxElement(node)) {
      opening = node.openingElement;
      children = node.children;
    }
    const isMotionTag = this.isMotionTag(opening, context);
    if (!isMotionTag) {
      skip('AnimatePresence around something else than a motion element');
    }
    const tag = opening.tagName.name.text;
    const motionAttributes = new Set(['key', 'initial', 'animate', 'exit', 'transition']);
    const kept = [];
    let motion = null;
    let key = null;
    for (const attribute of opening.attributes.properties) {
      if (ts.isJsxSpreadAttribute(attribute)) {
        const spread = this.expression(attribute.expression, context);
        const isPresence = spread.type === 'PresenceMotion' && motion === null;
        if (!isPresence) {
          skip('spread attributes on a motion element');
        }
        motion = spread;
        continue;
      }
      const name = attribute.name.getText(this.source);
      const presenceLook = this.presenceLookOf(name, attribute.initializer, context);
      if (presenceLook !== null) {
        const isSame = motion === null || motion.code === presenceLook.code;
        if (!isSame) {
          skip('motion element whose looks come from several presences');
        }
        motion = presenceLook;
        continue;
      }
      if (name === 'variants') {
        const expression = attribute.initializer?.expression;
        if (expression === undefined) {
          skip('motion element whose variants are not an expression');
        }
        motion = this.expression(expression, context);
        continue;
      }
      if (name === 'key') {
        key = attribute.initializer;
        continue;
      }
      if (motionAttributes.has(name)) {
        continue;
      }
      if (name === 'style') {
        skip('motion element with a style');
      }
      kept.push(attribute);
    }
    const playsLooks = motion !== null && motion.type === 'PresenceMotion';
    if (!playsLooks) {
      skip('motion element without Variants');
    }
    const playsPresence = opening.attributes.properties.some(isPresenceAttribute);
    if (!playsPresence) {
      this.motionSpec();
    }
    const element = this.intrinsic(tag, { properties: kept }, children, elementContext);
    return { element, motion, key, opening };
  }

  namespacePart(tagName, context) {
    const owner = tagName.expression;
    if (!ts.isIdentifier(owner)) {
      return null;
    }
    const binding = context.scope.get(owner.text);
    const isNamespace = binding !== undefined && binding.kind === 'namespace';
    if (!isNamespace) {
      return null;
    }
    const name = tagName.name.text;
    const partRow = binding.parts[name];
    if (partRow === undefined) {
      throw new Skip(`part ${owner.text}.${name}`, [`${binding.module}#${name}`]);
    }
    return { ...partRow, module: binding.module, row: binding.row };
  }

  attributesOf(attributes) {
    const list = [];
    for (const attribute of attributes.properties) {
      if (ts.isJsxSpreadAttribute(attribute)) {
        skip('spread attributes');
      }
      const name = attribute.name.getText(this.source);
      list.push({ name, initializer: attribute.initializer });
    }
    return list;
  }

  attributeValue(initializer, context) {
    if (initializer === undefined) {
      return { isPresent: true, value: value('true', 'bool') };
    }
    if (ts.isStringLiteral(initializer)) {
      return { literal: initializer.text, value: value(rustString(initializer.text), 'str') };
    }
    if (ts.isJsxExpression(initializer)) {
      const expression = initializer.expression;
      if (expression === undefined) {
        skip('empty attribute expression');
      }
      if (isJsx(expression)) {
        return { jsx: unwrap(expression) };
      }
      const item = this.expression(expression, context);
      return { value: item };
    }
    skip(`attribute value ${kindName(initializer)}`);
  }

  keyValue(initializer, context) {
    if (this.isLeptos) {
      return null;
    }
    const key = this.attributeValue(initializer, context).value;
    const isEnum = key.type.startsWith('enum:');
    if (!isEnum) {
      return key;
    }
    const indexName = context.indexName ?? null;
    if (indexName === null) {
      return this.enumText(key);
    }
    return value(indexName, 'i32');
  }

  intrinsic(tag, attributes, children, context) {
    const isSvg = tag === 'svg' || context.inSvg === true || SVG_CHILD_TAGS.has(tag);
    const attrs = [];
    let key = null;
    for (const { name, initializer } of this.attributesOf(attributes)) {
      if (name === 'key') {
        key = this.keyValue(initializer, context);
        continue;
      }
      if (name === 'ref') {
        attrs.push(...this.autoplayRefAttrs(initializer, context));
        continue;
      }
      if (name === 'dangerouslySetInnerHTML' || name === 'suppressHydrationWarning') {
        skip(`attribute ${name}`);
      }
      const isEvent = /^on[A-Z]/.test(name);
      if (isEvent) {
        attrs.push(this.elementEvent(name, initializer, context));
        continue;
      }
      const htmlName = this.htmlName(name, tag);
      const parsed = this.attributeValue(initializer, context);
      if (parsed.jsx !== undefined) {
        skip(`JSX in attribute ${name}`);
      }
      if (htmlName === 'style') {
        attrs.push({ kind: 'attr', name: 'style', ...this.styleValue(parsed) });
        continue;
      }
      attrs.push({ kind: 'attr', name: htmlName, ...this.attrValue(htmlName, parsed) });
    }
    const isDefaultable = tag === 'option' && context.optionDefaults !== undefined;
    if (isDefaultable) {
      this.markSelected(attrs, context.optionDefaults);
    }
    const isVoid = ['input', 'br', 'img', 'hr', 'meta', 'link', 'area', 'col', 'embed', 'source', 'track', 'wbr'].includes(tag);
    const childContext = { ...context, inSvg: isSvg, optionDefaults: undefined };
    const nodes = this.jsxChildren(children, childContext);
    if (isVoid && nodes.length > 0) {
      skip(`children inside <${tag}>`);
    }
    const hasTextareaValue = tag === 'textarea' && attrs.some((attr) => attr.name === 'value' || attr.name === 'defaultValue');
    if (hasTextareaValue) {
      skip('textarea with a value');
    }
    return { type: 'element', tag, attrs, children: nodes, key, isSvg };
  }

  optionDefaults(name, initializer) {
    const isLiteral = initializer !== undefined && ts.isStringLiteral(initializer);
    if (isLiteral) {
      return [initializer.text];
    }
    const expression = initializer?.expression;
    const isExpressionText = expression !== undefined && ts.isStringLiteral(expression);
    if (isExpressionText) {
      return [expression.text];
    }
    const isArray = expression !== undefined && ts.isArrayLiteralExpression(expression);
    if (!isArray) {
      skip(`${name} that is not a text or an array of texts`);
    }
    const texts = [];
    for (const element of expression.elements) {
      if (!ts.isStringLiteral(element)) {
        skip(`${name} with an item that is not a text`);
      }
      texts.push(element.text);
    }
    return texts;
  }

  markSelected(attrs, defaults) {
    const valueAttr = attrs.find((attr) => attr.name === 'value');
    if (valueAttr === undefined) {
      skip('option without a value inside a select with a default');
    }
    if (valueAttr.literal !== undefined) {
      const isDefault = defaults.includes(valueAttr.literal);
      if (isDefault) {
        attrs.push({ kind: 'attr', name: 'selected', flag: value('true', 'bool') });
      }
      return;
    }
    const item = valueAttr.expr;
    const isTextValue = item !== undefined && isText(item.type);
    if (!isTextValue) {
      skip('option value that is not a text inside a select with a default');
    }
    const left = this.parenthesised(item, 4);
    const tests = defaults.map((text) => `${left} == "${formatText(text)}"`);
    let precedence = PRECEDENCE['=='];
    const hasSeveral = tests.length > 1;
    if (hasSeveral) {
      precedence = PRECEDENCE['||'];
    }
    const code = tests.join(' || ');
    attrs.push({ kind: 'attr', name: 'selected', flag: value(code, 'bool', precedence, item.reads) });
  }

  htmlName(name, tag) {
    const mapped = REACT_ATTRIBUTES[name];
    if (mapped !== undefined) {
      return mapped;
    }
    const isPlain = /^[a-z][a-z0-9]*$/.test(name) || /^(aria|data)-[a-z0-9-]+$/.test(name);
    if (isPlain) {
      return name;
    }
    const isSvgCamel = ['viewBox', 'preserveAspectRatio', 'gradientUnits', 'gradientTransform', 'patternUnits', 'stdDeviation', 'pathLength'].includes(name);
    if (isSvgCamel) {
      return name;
    }
    skip(`attribute ${name} on <${tag}>`);
  }

  attrValue(htmlName, parsed) {
    if (parsed.literal !== undefined) {
      return { literal: parsed.literal };
    }
    let item = parsed.value;
    const isEnum = item.type.startsWith('enum:');
    if (isEnum) {
      item = this.enumText(item);
    }
    const isBooleanAttribute = BOOLEAN_ATTRIBUTES.has(htmlName);
    if (isBooleanAttribute) {
      if (item.type !== 'bool') {
        skip(`${htmlName} set to a ${item.type}`);
      }
      return { flag: item };
    }
    const isWrittenAsText = htmlName.startsWith('aria-') || htmlName.startsWith('data-');
    if (item.type === 'bool') {
      if (!isWrittenAsText) {
        skip(`${htmlName} set to a boolean`);
      }
      return { boolText: item };
    }
    if (item.type === 'option:bool') {
      if (!isWrittenAsText) {
        skip(`${htmlName} set to an optional boolean`);
      }
      if (item.reads.length > 0) {
        skip(`${htmlName} set to an optional boolean that follows state`);
      }
      return { optionalBoolText: item };
    }
    const isOptionalText = item.type === 'option:str' || item.type === 'option:String';
    if (isOptionalText) {
      const isClass = htmlName === 'class';
      const takesOptional = isWrittenAsText || isClass;
      if (!takesOptional) {
        skip(`${htmlName} set to an optional text`);
      }
      return { optionalText: item };
    }
    const isPrintable = isText(item.type) || isNumber(item.type);
    if (!isPrintable) {
      skip(`${htmlName} set to a ${item.type}`);
    }
    if (item.type === 'f64') {
      const isLiteralDecimal = /^-?[0-9]+\.[0-9]+$/.test(item.code);
      if (isLiteralDecimal) {
        const printed = String(Number(item.code));
        return { literal: printed };
      }
      this.useCrate('progress::number_text');
      const printed = value(`number_text(${item.code})`, 'String', 9, item.reads);
      return { expr: printed };
    }
    return { expr: item };
  }

  styleValue(parsed) {
    if (parsed.literal !== undefined) {
      return { literal: parsed.literal };
    }
    let item = parsed.value;
    const isStruct = item.type.startsWith('struct:');
    if (isStruct) {
      item = this.structStyle(item);
    }
    const isStyle = item.type === 'style' || item.type === 'str';
    if (!isStyle) {
      skip(`style set to a ${item.type}`);
    }
    return { expr: item };
  }

  structStyle(item) {
    const structName = item.type.slice('struct:'.length);
    const fields = this.structs.get(structName);
    if (fields === undefined) {
      skip(`style set to the unknown struct ${structName}`);
    }
    const pieces = [];
    let separator = '';
    for (const [key, field] of fields) {
      if (field.type !== 'str') {
        skip(`style set to a struct whose ${key} is a ${field.type}`);
      }
      field.isRead = true;
      pieces.push({ text: `${separator}${cssProperty(key)}:` });
      pieces.push({ code: `${this.parenthesised(item, 9)}.${field.rust}` });
      separator = ';';
    }
    return this.styleText(pieces, readsOf(item));
  }

  elementEvent(name, initializer, context) {
    const event = name.slice(2).toLowerCase();
    const givesClick = name === 'onClick';
    let valueType = undefined;
    if (name === 'onSubmit') {
      valueType = SUBMIT_EVENT;
    }
    const isPointer = name.startsWith('onPointer');
    if (isPointer) {
      valueType = POINTER_EVENT;
    }
    const isKey = name === 'onKeyDown' || name === 'onKeyUp';
    if (isKey) {
      valueType = KEYBOARD_EVENT;
    }
    const handler = this.handlerOf(initializer, name, context, valueType, givesClick);
    return { kind: 'event', event, handler };
  }

  handlerOf(initializer, name, context, valueType, givesClick = false, givesChange = false) {
    const isExpression = initializer !== undefined && ts.isJsxExpression(initializer) && initializer.expression !== undefined;
    if (!isExpression) {
      skip(`event ${name} without a handler`);
    }
    const isRenderOrRow = context.mode === 'render' || context.mode === 'list';
    if (!isRenderOrRow) {
      skip(`event ${name} inside a list`);
    }
    const expression = unwrap(initializer.expression);
    if (ts.isIdentifier(expression)) {
      const binding = context.scope.get(expression.text);
      const isSetter = binding !== undefined && binding.kind === 'setter';
      if (isSetter) {
        return this.setterHandler(binding.state, name, valueType);
      }
      const isHookMethod = binding !== undefined && binding.kind === 'hook-method';
      if (isHookMethod) {
        return this.hookMethodHandler(binding, name, valueType, context);
      }
      const isCallbackProp = binding !== undefined && binding.kind === 'callback-prop';
      if (isCallbackProp) {
        return this.callbackPropHandler(binding, name, valueType);
      }
      const isHandler = binding !== undefined && binding.kind === 'handler';
      if (!isHandler) {
        skip(`event ${name} set to ${expression.text}`);
      }
      if (binding.isCaptured === true) {
        binding.used = true;
      }
      const isAlsoCalled = binding.calls > 0;
      if (isAlsoCalled) {
        const takesOne = binding.params.length === 1;
        if (takesOne) {
          this.checkValueHandler(binding, valueType);
          if (!this.isLeptos) {
            return value(binding.rust, 'handler');
          }
          const [param] = binding.params;
          return value(`move |${param.rust}| ${binding.rust}(${param.rust})`, 'handler', 0);
        }
        if (binding.params.length > 0) {
          skip(`handler ${binding.rust} is both called and handed to an event`);
        }
        return value(`move |_| ${binding.rust}()`, 'handler', 0);
      }
      const takesParams = binding.params.length > 0;
      const isEnumFromText = valueType === 'String' && isEnumHandler(binding);
      if (isEnumFromText) {
        return this.enumFromTextHandler(binding);
      }
      const givesText = valueType === 'String' || valueType === 'option:String';
      const isNumberFromText = givesText && isNumberHandler(binding);
      if (isNumberFromText) {
        return this.numberFromTextHandler(binding, valueType);
      }
      if (takesParams) {
        this.checkValueHandler(binding, valueType);
      }
      return value(binding.rust, 'handler');
    }
    const isArrow = ts.isArrowFunction(expression) || ts.isFunctionExpression(expression);
    if (!isArrow) {
      skip(`event ${name} set to ${kindName(expression)}`);
    }
    const scope = new Scope(context.scope);
    const parameter = this.clickParameter(expression, name, givesClick, scope, valueType, givesChange);
    const handlerContext = { scope, mode: 'handler', frame: context.frame, returns: undefined };
    const statements = statementsOf(expression.body);
    const lines = this.inlineHandlerLines(statements, handlerContext, expression.body);
    const isOneLine = lines.length === 1;
    if (isOneLine) {
      const line = lines[0].trim().replace(/;$/, '');
      return value(`move |${parameter}| ${line}`, 'handler', 0);
    }
    const body = lines.map((line) => `    ${line}`).join('\n');
    const hoisted = context.frame.hoist(snake(`${name.slice(2)}_handler`), `move |${parameter}| {\n${body}\n}`);
    return value(hoisted, 'handler');
  }

  clickParameter(arrow, name, givesClick, scope, valueType, givesChange = false) {
    const parameters = arrow.parameters;
    if (parameters.length === 0) {
      return '_';
    }
    const [parameter] = parameters;
    const isOne = parameters.length === 1;
    const isNamed = isOne && ts.isIdentifier(parameter.name);
    const readsKey = isNamed && valueType === KEYBOARD_EVENT;
    if (readsKey) {
      const rust = localName(parameter.name.text);
      scope.set(parameter.name.text, { kind: 'local', rust, type: KEYBOARD_EVENT });
      return `${rust}: ${this.keyboardEventType()}`;
    }
    const readsPointer = isNamed && valueType === POINTER_EVENT;
    if (readsPointer) {
      const rust = localName(parameter.name.text);
      scope.set(parameter.name.text, { kind: 'local', rust, type: POINTER_EVENT });
      return `${rust}: ${this.pointerEventType()}`;
    }
    const isEventObject = valueType === MOUSE_EVENT || valueType === KEYBOARD_EVENT || valueType === POINTER_EVENT;
    const isValueEvent = valueType !== undefined && !isEventObject;
    const readsValue = isNamed && !givesClick && isValueEvent;
    const readsChange = readsValue && givesChange && valueType === 'String';
    if (readsChange) {
      const rust = localName(parameter.name.text);
      scope.set(parameter.name.text, { kind: 'change-event', rust });
      return `${rust}: String`;
    }
    if (readsValue) {
      const rust = localName(parameter.name.text);
      scope.set(parameter.name.text, { kind: 'local', rust, type: valueType });
      return `${rust}: ${rustTypeOf(valueType)}`;
    }
    const readsClick = isNamed && givesClick;
    if (!readsClick) {
      skip(`event ${name} reads its event`);
    }
    const rust = localName(parameter.name.text);
    scope.set(parameter.name.text, { kind: 'local', rust, type: MOUSE_EVENT });
    return `${rust}: ${this.mouseEventType()}`;
  }

  setterHandler(state, name, valueType) {
    const isSameType = valueType !== undefined && state.type === valueType;
    const readsNumber = valueType === 'String' && NUMBER_TYPES.has(state.type);
    const isSettable = isSameType || readsNumber;
    if (!isSettable) {
      skip(`event ${name} sets ${state.rust} from a ${valueType}`);
    }
    state.isSet = true;
    if (state.isCaptured === true) {
      state.used = true;
    }
    if (readsNumber) {
      const parsed = `value.parse::<${state.type}>()`;
      return value(`move |value: String| { if let Ok(number) = ${parsed} { ${state.rust}.set(number) } }`, 'handler', 0);
    }
    return value(`move |value: ${rustTypeOf(valueType)}| ${state.rust}.set(value)`, 'handler', 0);
  }

  enumFromTextHandler(binding) {
    const [param] = binding.params;
    const enumName = param.type.slice('enum:'.length);
    const fromText = this.enumFromTextHelper(enumName);
    const call = `${binding.rust}(${param.rust})`;
    const code = `move |value: String| if let Some(${param.rust}) = ${fromText}(&value) { ${call} }`;
    return value(code, 'handler', 0);
  }

  numberFromTextHandler(binding, valueType) {
    const [param] = binding.params;
    const call = `${binding.rust}(${param.rust})`;
    const parsed = `value.parse::<${param.type}>()`;
    const isOptional = valueType === 'option:String';
    if (isOptional) {
      let code = `move |value: Option<String>| { let Some(value) = value else { return; }; if let Ok(${param.rust}) = ${parsed} { ${call} } }`;
      if (this.isLeptos) {
        code = `{${code}}`;
      }
      return value(code, 'handler', 0);
    }
    const code = `move |value: String| { if let Ok(${param.rust}) = ${parsed} { ${call} } }`;
    return value(code, 'handler', 0);
  }

  checkValueHandler(binding, valueType) {
    const hasOneParam = binding.params.length === 1;
    if (!hasOneParam) {
      skip(`handler ${binding.rust} reads its event`);
    }
    const [param] = binding.params;
    const givesValue = valueType !== undefined;
    const isSameType = givesValue && param.type === valueType;
    if (!isSameType) {
      skip(`handler ${binding.rust} reads its event`);
    }
  }

  inlineHandlerLines(statements, context, original) {
    const isSynthetic = !ts.isBlock(original);
    if (!isSynthetic) {
      return this.block(statements, context, 0);
    }
    const [statement] = statements;
    return this.expressionStatement(statement.expression, context);
  }

  icon(rust, attributes, children, context) {
    if (children.length > 0) {
      skip('children inside an icon');
    }
    this.useIcon(rust);
    const keys = [];
    const props = this.iconProps(attributes, context, keys);
    const [key = null] = keys;
    return { type: 'icon', rust, props, key };
  }

  memberIcon(opening, children, context) {
    const item = this.expression(opening.tagName, context);
    const isComponentField = item.type === 'fn() -> AnyView' || item.type === 'fn() -> Element';
    if (isComponentField) {
      return this.memberComponent(item, opening, children);
    }
    if (item.type !== 'Icon') {
      skip(`JSX tag of type ${item.type}`);
    }
    if (children.length > 0) {
      skip('children inside an icon');
    }
    const props = this.iconProps(opening.attributes, context);
    return { type: 'dynamic-icon', code: item.code, props };
  }

  memberComponent(item, opening, children) {
    const hasAttributes = opening.attributes.properties.length > 0;
    if (hasAttributes) {
      skip('attributes on a component a row holds');
    }
    if (children.length > 0) {
      skip('children inside a component a row holds');
    }
    return { type: 'view-call', code: `(${item.code})()` };
  }

  dynamicIcon(binding, attributes, children, context) {
    if (children.length > 0) {
      skip('children inside an icon');
    }
    this.needsIconTypes = true;
    binding.used = true;
    const props = this.iconProps(attributes, context);
    return { type: 'dynamic-icon', code: binding.code ?? binding.rust, props };
  }

  iconProps(attributes, context, keys = undefined) {
    const props = [];
    for (const { name, initializer } of this.attributesOf(attributes)) {
      const parsed = this.attributeValue(initializer, context);
      if (name === 'className') {
        props.push({ kind: 'class', ...this.textProp(parsed, 'className') });
        continue;
      }
      if (name === 'fill') {
        props.push({ kind: 'fill', ...this.textProp(parsed, 'fill') });
        continue;
      }
      if (name === 'aria-hidden') {
        const isTrue = parsed.literal === 'true' || parsed.value?.code === 'true';
        if (!isTrue) {
          skip('icon with aria-hidden other than true');
        }
        continue;
      }
      if (name === 'strokeWidth' || name === 'size') {
        const isNumberValue = parsed.value !== undefined && isNumber(parsed.value.type);
        if (!isNumberValue) {
          skip(`icon ${name} that is not a number`);
        }
        const rust = ICON_NUMBER_PROPS[name];
        props.push({ kind: 'number', rust, value: this.floatLiteral(parsed.value) });
        continue;
      }
      const takesKey = name === 'key' && keys !== undefined;
      if (takesKey) {
        keys.push(this.keyValue(initializer, context));
        continue;
      }
      if (name === 'key') {
        skip('key on an icon');
      }
      const htmlName = this.htmlName(name, 'svg');
      props.push({ kind: 'attr', name: htmlName, ...this.attrValue(htmlName, parsed) });
    }
    return props;
  }

  floatLiteral(item) {
    if (item.type === 'f64') {
      return item;
    }
    const isLiteral = /^-?[0-9]+$/.test(item.code);
    if (isLiteral) {
      return value(`${item.code}.0`, 'f64');
    }
    return this.widenedToFloat(item);
  }

  widenedToFloat(item) {
    if (item.type === 'usize') {
      const receiver = this.parenthesised(item, 9);
      return value(`${receiver} as f64`, 'f64', 2.5, item.reads);
    }
    return value(`f64::from(${item.code})`, 'f64', 9, item.reads);
  }

  textProp(parsed, name) {
    if (parsed.literal !== undefined) {
      return { literal: parsed.literal };
    }
    const item = parsed.value;
    const isOptionalText = item.type === 'option:String' || item.type === 'option:str';
    if (isOptionalText) {
      return { expr: item };
    }
    const isEnum = item.type.startsWith('enum:');
    if (isEnum) {
      return { expr: this.enumText(item) };
    }
    const isWholeNumber = item.type === 'i32' || item.type === 'usize';
    if (isWholeNumber) {
      const receiver = this.parenthesised(item, 9);
      return { expr: value(`${receiver}.to_string()`, 'String', 9, item.reads) };
    }
    if (!isText(item.type)) {
      skip(`${name} set to a ${item.type}`);
    }
    return { expr: item };
  }

  part(binding, attributes, children, context) {
    const rendered = this.renderedElementProp(binding, attributes);
    if (rendered !== null) {
      return this.renderedPart(binding, rendered, attributes, children, context);
    }
    const isLocal = binding.isLocal === true;
    const isCratePart = binding.crateUse !== undefined;
    if (isCratePart) {
      this.useCrate(binding.crateUse);
    }
    const isItemPart = !isLocal && !isCratePart;
    if (isItemPart) {
      this.useItem(binding.row.path, binding.rust);
    }
    const props = [];
    let key = null;
    let optionDefaults;
    for (const { name, initializer } of this.attributesOf(attributes)) {
      if (name === 'key') {
        key = this.keyValue(initializer, context);
        continue;
      }
      const prop = binding.props[name];
      const isOptionDefaults = prop?.kind === 'selected-options';
      if (isOptionDefaults) {
        optionDefaults = this.optionDefaults(name, initializer);
        continue;
      }
      if (prop !== undefined) {
        const translated = this.partProp(binding, name, prop, initializer, context);
        const isSeveral = Array.isArray(translated);
        if (isSeveral) {
          props.push(...translated);
          continue;
        }
        if (translated !== null) {
          props.push(translated);
        }
        continue;
      }
      const elementProps = binding.attributes?.elementProps ?? [];
      const isElementProp = elementProps.includes(name);
      const isAttribute = /^(aria|data)-[a-z0-9-]+$/.test(name) || ['id', 'title', 'role', 'placeholder', 'name', 'style', 'tabIndex', 'hidden'].includes(name) || isElementProp;
      if (!isAttribute) {
        throw new Skip(`prop ${name} on ${binding.rust}`, [`${binding.module}#${binding.rust}.${name}`]);
      }
      const passes = binding.attributes?.leptos;
      if (passes === 'none') {
        skip(`attribute ${name} on ${binding.rust}`);
      }
      const htmlName = this.htmlName(name, binding.rust);
      const isDioxusExtra = htmlName === 'placeholder' && binding.attributes?.dioxusExtra !== undefined;
      const quotedNames = binding.attributes?.dioxusQuoted ?? [];
      const isQuoted = quotedNames.includes(htmlName);
      const isGlobal = htmlName !== 'placeholder' && htmlName !== 'name';
      const isPassed = isGlobal || isDioxusExtra || isQuoted;
      if (!isPassed) {
        skip(`attribute ${name} on ${binding.rust}`);
      }
      const parsed = this.attributeValue(initializer, context);
      if (htmlName === 'style') {
        props.push({ kind: 'attr', name: 'style', ...this.styleValue(parsed) });
        continue;
      }
      props.push({ kind: 'attr', name: htmlName, quoted: isQuoted, ...this.attrValue(htmlName, parsed) });
    }
    const each = this.eachChild(binding, children);
    if (each !== null) {
      props.push(each);
      children = [];
    }
    let childContext = context;
    const providesContext = binding.context === true;
    if (providesContext) {
      childContext = { ...context, inContext: true };
    }
    const hasOptionDefaults = optionDefaults !== undefined;
    if (hasOptionDefaults) {
      childContext = { ...childContext, optionDefaults };
    }
    const nodes = this.jsxChildren(children, childContext);
    const takesChildren = binding.children !== false;
    if (!takesChildren && nodes.length > 0) {
      skip(`children inside ${binding.rust}`);
    }
    const required = Object.entries(binding.props).filter(([, prop]) => prop.required);
    for (const [name, prop] of required) {
      const isGiven = props.some((entry) => entry.rust === prop.rust);
      if (!isGiven) {
        skip(`${binding.rust} without ${name}`);
      }
    }
    const callsChildren = binding.childrenFn === true;
    return { type: 'part', rust: binding.rust, props, children: nodes, key, takesChildren, callsChildren };
  }

  eachChild(binding, children) {
    const each = binding.eachChild;
    if (each === undefined) {
      return null;
    }
    const drawn = children.filter((child) => !isBlankText(child));
    const [child] = drawn;
    const isOneExpression = drawn.length === 1 && ts.isJsxExpression(child);
    if (!isOneExpression) {
      return null;
    }
    const callback = unwrap(child.expression);
    const isArrow = callback !== undefined && ts.isArrowFunction(callback);
    if (!isArrow) {
      return null;
    }
    const [parameter] = callback.parameters;
    const isOneName = callback.parameters.length === 1 && ts.isIdentifier(parameter.name);
    if (!isOneName) {
      skip(`${binding.rust}'s item function without one named parameter`);
    }
    const { declarations, jsx } = this.callbackParts(callback);
    const hasDeclarations = declarations.length > 0;
    if (hasDeclarations) {
      skip(`${binding.rust}'s item function declares constants`);
    }
    const rowName = localName(parameter.name.text);
    const scope = new Scope(this.scope);
    scope.set(parameter.name.text, { kind: 'item', rust: rowName, struct: each.struct });
    const frame = new Frame([rowName]);
    const eachContext = { scope, mode: 'list', frame, returns: undefined, inLoop: true, indexName: null };
    const nodes = this.jsxNode(jsx, eachContext);
    if (nodes.length !== 1) {
      skip(`${binding.rust}'s item function draws several nodes`);
    }
    const [row] = nodes;
    this.useItem(binding.row.path, each.struct);
    const helper = this.helperName(snake(`draw_${parameter.name.text}`));
    const outerFrame = this.currentFrame;
    this.currentFrame = frame;
    let code;
    if (this.isLeptos) {
      code = this.leptosEachHelper(helper, rowName, each.struct, row, frame);
    } else {
      code = this.dioxusEachHelper(helper, rowName, each.struct, row, frame);
    }
    this.currentFrame = outerFrame;
    this.helpers.push(code);
    let handed = helper;
    if (this.isLeptos) {
      handed = `Callback::new(${helper})`;
    }
    return { kind: 'value', rust: each.rust, value: value(handed, 'handler') };
  }

  leptosEachHelper(helper, rowName, struct, row, frame) {
    const view = this.leptosView(row, 1);
    const last = view.length - 1;
    view[last] = `${view[last]}.into_any()`;
    const bodyLines = frame.lines.map((line) => this.indent(line, 1));
    const lines = [`fn ${helper}(${rowName}: ${struct}) -> AnyView {`, ...bodyLines, ...view, '}'];
    return lines.join('\n');
  }

  dioxusEachHelper(helper, rowName, struct, row, frame) {
    const tagLines = this.dioxusNode(row, 2);
    const bodyLines = frame.lines.map((line) => this.indent(line, 1));
    const lines = [`fn ${helper}(${rowName}: ${struct}) -> Element {`, ...bodyLines, '    rsx! {', ...tagLines, '    }', '}'];
    return lines.join('\n');
  }

  itemValueProp(binding, name, prop, initializer, context) {
    const expression = unwrap(initializer?.expression);
    const isName = expression !== undefined && ts.isIdentifier(expression);
    if (!isName) {
      skip(`${name} on ${binding.rust} is not an item`);
    }
    const item = context.scope.get(expression.text);
    const isItem = item !== undefined && item.kind === 'item';
    if (!isItem) {
      skip(`${name} on ${binding.rust} set to ${expression.text}, which is no item`);
    }
    const field = this.itemField(item, prop.field);
    return { kind: 'value', rust: prop.rust, value: field };
  }

  partProp(binding, name, prop, initializer, context) {
    if (prop.kind === 'drop') {
      return null;
    }
    if (prop.kind === 'item-value') {
      return this.itemValueProp(binding, name, prop, initializer, context);
    }
    if (prop.kind === 'event') {
      return this.eventProp(prop, name, initializer, context);
    }
    if (prop.kind === 'texts') {
      return this.textsProp(binding, name, prop, initializer, context);
    }
    if (prop.kind === 'text-slice') {
      return this.textSliceProp(binding, name, prop, initializer);
    }
    if (prop.kind === 'count-slice') {
      return this.countSliceProp(binding, name, prop, initializer);
    }
    if (prop.kind === 'numbers') {
      return this.numbersProp(binding, name, prop, initializer);
    }
    if (prop.kind === 'item-labels') {
      return this.itemLabelsProp(binding, name, prop, initializer);
    }
    if (prop.kind === 'node-ref') {
      return this.nodeRefProp(binding, initializer, context);
    }
    if (prop.kind === 'number-format-options') {
      return this.numberFormatOptionsProp(binding, name, prop, initializer, context);
    }
    if (prop.kind === 'hook-signal') {
      return this.hookSignalProp(binding, name, prop, initializer, context);
    }
    if (prop.kind === 'optional-text') {
      return this.optionalTextProp(binding, name, prop, initializer, context);
    }
    if (prop.kind === 'enum') {
      const looked = this.textRecordProp(binding, name, prop, initializer, context);
      if (looked !== null) {
        return looked;
      }
    }
    const parsed = this.attributeValue(initializer, context);
    if (prop.kind === 'enum') {
      return this.enumProp(binding, name, prop, parsed);
    }
    if (prop.kind === 'string') {
      return { kind: 'string', rust: prop.rust, ...this.textProp(parsed, name) };
    }
    if (prop.kind === 'bool') {
      const item = parsed.value;
      const isOptional = item.type === 'option:bool';
      if (isOptional) {
        const code = `${this.parenthesised(item, 9)}.unwrap_or_default()`;
        const unwrapped = value(code, 'bool', 9, item.reads);
        return { kind: 'bool', rust: prop.rust, value: unwrapped };
      }
      if (item.type !== 'bool') {
        skip(`${name} on ${binding.rust} set to a ${item.type}`);
      }
      return { kind: 'bool', rust: prop.rust, value: item };
    }
    if (prop.kind === 'number') {
      const item = parsed.value;
      const isGiven = item !== undefined;
      const isPropNumber = isGiven && item.type === prop.number;
      const isKnownNumber = isGiven && isNumber(item.type);
      const isNumberItem = isKnownNumber || isPropNumber;
      if (!isNumberItem) {
        skip(`${name} on ${binding.rust} is not a number`);
      }
      const isNamedUnsigned = prop.number === 'u32' && !isWholeLiteral(item);
      const isCountProp = prop.number === 'usize' || isNamedUnsigned;
      const isOtherNumber = item.type !== prop.number;
      const needsCount = isCountProp && isOtherNumber;
      if (needsCount) {
        const count = this.convert(item, prop.number, `${name} on ${binding.rust}`);
        const countItem = value(count, prop.number, 9, item.reads);
        return { kind: 'number', rust: prop.rust, number: prop.number, value: countItem };
      }
      return { kind: 'number', rust: prop.rust, number: prop.number, value: item };
    }
    if (prop.kind === 'render-link') {
      return this.renderLink(binding, parsed, context);
    }
    if (prop.kind === 'render-tag') {
      return this.renderTag(binding, prop, parsed);
    }
    if (prop.kind === 'render-button') {
      return this.renderButton(binding, prop, parsed, context);
    }
    if (prop.kind === 'view') {
      return this.viewProp(binding, name, prop, parsed, context);
    }
    if (prop.kind === 'value') {
      return this.valueProp(binding, name, prop, parsed, initializer);
    }
    skip(`prop kind ${prop.kind}`);
  }

  hookSignalProp(binding, name, prop, initializer, context) {
    const expression = unwrap(initializer?.expression);
    const isName = expression !== undefined && ts.isIdentifier(expression);
    if (!isName) {
      skip(`${name} on ${binding.rust} is not a hook's signal`);
    }
    const signal = context.scope.get(expression.text);
    const isSignal = signal !== undefined && signal.isHookSignal === true && signal.type === prop.type;
    if (!isSignal) {
      skip(`${name} on ${binding.rust} set to ${expression.text}`);
    }
    if (this.isLeptos) {
      return { kind: 'value', rust: prop.rust, value: value(signal.rust, prop.type) };
    }
    return { kind: 'value', rust: prop.rust, value: value(`${signal.rust}()`, prop.type, 9, [signal.rust]) };
  }

  optionalTextProp(binding, name, prop, initializer, context) {
    const parsed = this.attributeValue(initializer, context);
    const text = this.textProp(parsed, name);
    let item = text.expr;
    if (text.literal !== undefined) {
      item = value(`${rustString(text.literal)}.to_string()`, 'String', 9, []);
    }
    const isStatic = item.type === 'str';
    if (isStatic) {
      item = value(`${this.parenthesised(item, 9)}.to_string()`, 'String', 9, item.reads);
    }
    const given = `Some(${item.code})`;
    const isReactive = item.reads.length > 0;
    let code = given;
    if (this.isLeptos && isReactive) {
      code = `Signal::derive(move || ${given})`;
    }
    return { kind: 'value', rust: prop.rust, value: value(code, 'option:String', 9, item.reads) };
  }

  numberFormatOptionsProp(binding, name, prop, initializer, context) {
    const expression = initializer?.expression;
    const built = this.builtNumberFormat(expression, context);
    if (built !== null) {
      return { kind: 'value', rust: prop.rust, value: built };
    }
    const options = this.numberFormatOptionsOf(expression);
    if (options === null) {
      skip(`${name} on ${binding.rust} is no constant of number format options`);
    }
    this.useNumberFormatOptions(options);
    return { kind: 'value', rust: prop.rust, value: value(options.rust, 'number-format-options') };
  }

  nodeRefProp(binding, initializer, context) {
    const expression = initializer?.expression;
    const isName = expression !== undefined && ts.isIdentifier(expression);
    if (!isName) {
      skip(`ref on ${binding.rust} is not a name`);
    }
    const ref = context.scope.get(expression.text);
    const isFocusRef = ref !== undefined && ref.kind === 'focus-ref';
    if (!isFocusRef) {
      skip(`ref on ${binding.rust} is not a focus ref`);
    }
    return { kind: 'node-ref', rust: ref.rust };
  }

  valueProp(binding, name, prop, parsed, initializer) {
    let item = parsed.value;
    if (item === undefined) {
      skip(`${name} on ${binding.rust} is no value`);
    }
    const isEnum = prop.type.startsWith('enum:');
    const isText = item.type === 'str' && /^"/.test(item.code);
    const isEnumText = isEnum && isText;
    if (isEnumText) {
      let written = initializer;
      if (ts.isJsxExpression(initializer)) {
        written = initializer.expression;
      }
      const variant = this.enumValue(prop.type, written, `${name} on ${binding.rust}`);
      return { kind: 'value', rust: prop.rust, value: value(variant, prop.type) };
    }
    const isOwnedText = item.type === 'String' && prop.type === 'str';
    if (isOwnedText) {
      throw new OwnedTextProp(binding.rust, name);
    }
    const isOwnedList = prop.type.startsWith('array:enum:') && item.type === `vec:${prop.type.slice('array:'.length)}`;
    if (isOwnedList) {
      throw new OwnedListProp(binding.rust, name);
    }
    const isTextWidening = item.type === 'str' && prop.type === 'String';
    if (isTextWidening) {
      const widened = value(this.convert(item, 'String', `${name} on ${binding.rust}`), 'String', 9, item.reads);
      return { kind: 'value', rust: prop.rust, value: widened };
    }
    const isNamedText = item.type === 'String' && /^[a-z_][a-z0-9_]*$/.test(item.code);
    if (isNamedText) {
      const copy = value(`${item.code}.clone()`, 'String', 9, item.reads);
      return { kind: 'value', rust: prop.rust, value: copy };
    }
    const isPlaceAsNumber = item.type === 'usize' && isNumber(prop.type);
    if (isPlaceAsNumber) {
      const code = this.convert(item, prop.type, `${name} on ${binding.rust}`);
      item = value(code, prop.type, 9, item.reads);
    }
    const isFloatToWhole = item.type === 'f64' && prop.floatKey !== undefined;
    if (isFloatToWhole) {
      this.widen(prop.floatKey);
    }
    if (item.type !== prop.type) {
      skip(`${name} on ${binding.rust} set to a ${item.type}`);
    }
    if (item.reads.length > 0) {
      return this.stateProp(binding, name, prop, item);
    }
    const isConstantStruct = prop.type.startsWith('struct:') && /^[A-Z][A-Z0-9_]*(\.[a-z_][a-z0-9_]*)*$/.test(item.code);
    const isLent = isConstantStruct && !this.isStateCopy(prop.type.slice('struct:'.length));
    if (isLent) {
      return { kind: 'value', rust: prop.rust, value: value(`&${item.code}`, prop.type, 9, []) };
    }
    return { kind: 'value', rust: prop.rust, value: item };
  }

  stateProp(binding, name, prop, item) {
    if (!this.isLeptos) {
      return { kind: 'value', rust: prop.rust, value: item };
    }
    if (prop.isReactive !== true) {
      throw new ReactiveProp(binding.rust, name);
    }
    const code = signalOf(item);
    return { kind: 'value', rust: prop.rust, value: value(code, prop.type) };
  }

  textConstantOf(node) {
    const inner = unwrap(node);
    if (!ts.isIdentifier(inner)) {
      return null;
    }
    const binding = this.scope.get(inner.text);
    const isTextConstant = binding !== undefined && binding.kind === 'const' && binding.type === 'str';
    if (!isTextConstant) {
      return null;
    }
    return binding;
  }

  textsStateProp(binding, name, prop, node, context) {
    const item = this.expression(node, context);
    if (item.type !== 'vec:String') {
      skip(`${name} on ${binding.rust} set to a ${item.type}`);
    }
    if (this.isLeptos) {
      const signal = value(derivedSignal(item.code), 'vec:String', 9, item.reads);
      return { kind: 'value', rust: prop.rust, value: signal };
    }
    return { kind: 'value', rust: prop.rust, value: item };
  }

  textsProp(binding, name, prop, initializer, context) {
    const isExpression = initializer !== undefined && ts.isJsxExpression(initializer) && initializer.expression !== undefined;
    if (!isExpression) {
      skip(`${name} on ${binding.rust} is no list`);
    }
    const list = unwrap(initializer.expression);
    const isList = ts.isArrayLiteralExpression(list);
    if (!isList) {
      return this.textsStateProp(binding, name, prop, list, context);
    }
    const texts = [];
    for (const element of list.elements) {
      const constant = this.textConstantOf(element);
      if (constant !== null) {
        this.useConstant(constant);
        texts.push(`${constant.rust}.to_string()`);
        continue;
      }
      const isText = ts.isStringLiteral(element) || ts.isNoSubstitutionTemplateLiteral(element);
      if (!isText) {
        skip(`${name} on ${binding.rust} lists ${kindName(element)}`);
      }
      texts.push(`${rustString(element.text)}.to_string()`);
    }
    const code = `vec![${texts.join(', ')}]`;
    return { kind: 'value', rust: prop.rust, value: value(code, 'vec:String') };
  }

  textSliceProp(binding, name, prop, initializer) {
    const isExpression = initializer !== undefined && ts.isJsxExpression(initializer) && initializer.expression !== undefined;
    if (!isExpression) {
      skip(`${name} on ${binding.rust} is no list`);
    }
    const list = unwrap(initializer.expression);
    const isList = ts.isArrayLiteralExpression(list);
    if (!isList) {
      skip(`${name} on ${binding.rust} set to ${kindName(list)}`);
    }
    const texts = [];
    for (const element of list.elements) {
      const isText = ts.isStringLiteral(element) || ts.isNoSubstitutionTemplateLiteral(element);
      if (!isText) {
        skip(`${name} on ${binding.rust} lists ${kindName(element)}`);
      }
      texts.push(rustString(element.text));
    }
    const code = `&[${texts.join(', ')}]`;
    return { kind: 'value', rust: prop.rust, value: value(code, 'array:str', 8) };
  }

  countSliceProp(binding, name, prop, initializer) {
    const expression = initializer?.expression;
    const isName = expression !== undefined && ts.isIdentifier(unwrap(expression));
    if (!isName) {
      skip(`${name} on ${binding.rust} is not a module array`);
    }
    const list = this.scope.get(unwrap(expression).text);
    const isCountList = list !== undefined && list.kind === 'const' && list.type === 'array:usize';
    if (!isCountList) {
      skip(`${name} on ${binding.rust} is not a module array of counts`);
    }
    this.useConstant(list);
    return { kind: 'value', rust: prop.rust, value: value(`&${list.rust}`, 'array:usize', 8) };
  }

  viewProp(binding, name, prop, parsed, context) {
    if (parsed.jsx === undefined) {
      skip(`${name} on ${binding.rust} is not an element`);
    }
    const nodes = this.jsxNode(parsed.jsx, context);
    const [node] = nodes;
    const isIcon = nodes.length === 1 && node.type === 'icon';
    if (!isIcon) {
      skip(`${name} on ${binding.rust} draws something else than an icon`);
    }
    if (iconReadsState(node.props)) {
      skip(`${name} on ${binding.rust} reads state`);
    }
    return { kind: 'view', rust: prop.rust, node };
  }

  renderedElementProp(binding, attributes) {
    const prop = binding.props.render;
    const drawsElement = prop !== undefined && prop.kind === 'render-element';
    if (!drawsElement) {
      return null;
    }
    for (const { name } of this.attributesOf(attributes)) {
      if (name === 'render') {
        return prop;
      }
    }
    return null;
  }

  renderedPart(binding, prop, attributes, children, context) {
    let element = null;
    let variantCode = null;
    let classProp = null;
    const callerAttributes = [];
    for (const attribute of attributes.properties) {
      if (ts.isJsxSpreadAttribute(attribute)) {
        skip('spread attributes');
      }
      const name = attribute.name.getText(this.source);
      if (name === 'render') {
        element = this.renderElement(binding, attribute.initializer, context);
        continue;
      }
      if (name === prop.variant) {
        const parsed = this.attributeValue(attribute.initializer, context);
        const enumProp = binding.props[name];
        variantCode = this.enumProp(binding, name, enumProp, parsed).code;
        continue;
      }
      if (name === 'className') {
        const parsed = this.attributeValue(attribute.initializer, context);
        classProp = this.textProp(parsed, name);
        continue;
      }
      const isAttribute = /^(aria|data)-[a-z0-9-]+$/.test(name) || name === 'key';
      if (!isAttribute) {
        throw new Skip(`prop ${name} on ${binding.rust} drawn as its render element`, [`${binding.module}#${binding.rust}.${name}`]);
      }
      callerAttributes.push(attribute);
    }
    if (variantCode === null) {
      const variantProp = binding.props[prop.variant];
      this.useEnum(binding, variantProp);
      variantCode = `${variantProp.enum}::${prop.defaultVariant}`;
    }
    this.useItem(binding.row.path, prop.classes);
    const classes = this.renderedClasses(prop, variantCode, classProp);
    const slot = { kind: 'attr', name: 'data-slot', literal: prop.slot };
    const classAttribute = { kind: 'attr', name: 'class', expr: classes };
    const callerAttributeList = ts.factory.createJsxAttributes(callerAttributes);
    const caller = this.intrinsic(element.tag, callerAttributeList, children, context);
    const attrs = [...element.attrs, slot, classAttribute, ...caller.attrs];
    return { ...caller, attrs };
  }

  renderElement(binding, initializer, context) {
    const parsed = this.attributeValue(initializer, context);
    const jsx = parsed.jsx;
    const isSelfClosing = jsx !== undefined && ts.isJsxSelfClosingElement(jsx);
    if (!isSelfClosing) {
      skip(`render on ${binding.rust} is not one element`);
    }
    const tag = this.tagName(jsx);
    const isIntrinsic = /^[a-z]/.test(tag);
    if (!isIntrinsic) {
      skip(`render on ${binding.rust} draws the component ${tag}`);
    }
    const element = this.intrinsic(tag, jsx.attributes, [], context);
    const setsClass = element.attrs.some((attr) => attr.name === 'class');
    if (setsClass) {
      skip(`render on ${binding.rust} with its own className`);
    }
    return element;
  }

  renderedClasses(prop, variantCode, classProp) {
    const variantClasses = `&${prop.classes}(${variantCode})`;
    const pieces = [variantClasses];
    let reads = [];
    if (classProp !== null && classProp.literal !== undefined) {
      pieces.push(rustString(classProp.literal));
    }
    if (classProp !== null && classProp.expr !== undefined) {
      const item = classProp.expr;
      reads = item.reads;
      let borrow = '';
      if (item.type === 'String') {
        borrow = '&';
      }
      pieces.push(`${borrow}${item.code}`);
    }
    this.useCrate('cn');
    const code = `cn(&[${pieces.join(', ')}])`;
    return value(code, 'String', 9, reads);
  }

  enumProp(binding, name, prop, parsed) {
    const isPresentAlone = parsed.isPresent === true && prop.present !== undefined;
    if (isPresentAlone) {
      this.useEnum(binding, prop);
      return { kind: 'enum', rust: prop.rust, code: `${prop.enum}::${prop.present}` };
    }
    const chosen = parsed.value;
    const isComputed = parsed.literal === undefined && chosen !== undefined;
    const isChosenVariant = isComputed && chosen.type === `enum:${prop.enum}`;
    const isFixedChoice = isChosenVariant && chosen.reads.length === 0;
    if (isFixedChoice) {
      this.useEnum(binding, prop);
      return { kind: 'enum', rust: prop.rust, code: chosen.code };
    }
    const isFollowedChoice = isChosenVariant && prop.reactive === true;
    if (isFollowedChoice) {
      this.useEnum(binding, prop);
      return { kind: 'enum', rust: prop.rust, code: chosen.code, reads: chosen.reads };
    }
    if (parsed.literal === undefined) {
      skip(`${name} on ${binding.rust} is not a literal`);
    }
    const variant = prop.values[parsed.literal];
    if (variant === undefined) {
      skip(`${name}='${parsed.literal}' on ${binding.rust}`);
    }
    this.useEnum(binding, prop);
    return { kind: 'enum', rust: prop.rust, code: `${prop.enum}::${variant}` };
  }

  useEnum(binding, prop) {
    if (prop.enumCrate === true) {
      this.useCrate(prop.enum);
      return;
    }
    if (typeof prop.enumCrate === 'string') {
      this.useCrate(`${prop.enumCrate}::${prop.enum}`);
      return;
    }
    const path = prop.enumPath ?? binding.row.path;
    this.useItem(path, prop.enum);
  }

  eventProp(prop, name, initializer, context) {
    const raw = this.rawEventHandler(prop, name, initializer, context);
    if (raw !== null) {
      return raw;
    }
    const givesClick = prop.event === 'MouseEvent';
    const givesKey = prop.event === 'KeyboardEvent';
    let valueType = prop.value;
    if (givesKey) {
      valueType = KEYBOARD_EVENT;
    }
    const givesChange = prop.event === 'change';
    const handler = this.handlerOf(initializer, name, context, valueType, givesClick, givesChange);
    const rust = prop[this.flavour];
    return { kind: 'event', rust, handler };
  }

  renderTag(binding, prop, parsed) {
    const jsx = parsed.jsx;
    const isSelfClosing = jsx !== undefined && ts.isJsxSelfClosingElement(jsx);
    if (!isSelfClosing) {
      skip(`render on ${binding.rust} is not a self-closing element`);
    }
    const hasAttributes = jsx.attributes.properties.length > 0;
    if (hasAttributes) {
      skip(`render on ${binding.rust} with attributes`);
    }
    const tag = jsx.tagName.getText(this.source);
    const variant = prop.tags[tag];
    if (variant === undefined) {
      skip(`render={<${tag} />} on ${binding.rust}`);
    }
    this.useEnum(binding, prop);
    return { kind: 'enum', rust: prop.rust, code: `${prop.enum}::${variant}` };
  }

  renderLink(binding, parsed, context) {
    const jsx = parsed.jsx;
    if (jsx === undefined) {
      skip(`render on ${binding.rust} is not JSX`);
    }
    const isAnchor = ts.isJsxSelfClosingElement(jsx) && ts.isIdentifier(jsx.tagName) && jsx.tagName.text === 'a';
    if (!isAnchor) {
      skip(`render on ${binding.rust} draws something else than <a />`);
    }
    let href = null;
    for (const attribute of jsx.attributes.properties) {
      const isHref = ts.isJsxAttribute(attribute) && attribute.name.getText(this.source) === 'href';
      const hasValue = isHref && attribute.initializer !== undefined;
      if (!hasValue) {
        skip(`render on ${binding.rust} with another attribute than href`);
      }
      const hrefValue = this.attributeValue(attribute.initializer, context);
      href = this.textProp(hrefValue, 'href');
    }
    if (href === null) {
      skip(`render on ${binding.rust} without href`);
    }
    return { kind: 'string', rust: 'href', ...href };
  }

  renderButton(binding, prop, parsed, context) {
    const jsx = parsed.jsx;
    const isSelfClosing = jsx !== undefined && ts.isJsxSelfClosingElement(jsx);
    if (!isSelfClosing) {
      skip(`render on ${binding.rust} is not one element`);
    }
    const tag = this.tagName(jsx);
    if (tag === 'button') {
      return this.renderPlainButton(binding, prop, jsx, context);
    }
    if (tag !== 'Button') {
      skip(`render on ${binding.rust} draws ${tag}`);
    }
    const buttonRow = MODULES['@/registry/ndeko/ui/button'];
    const buttonBinding = { ...buttonRow.exports.Button, row: buttonRow, module: '@/registry/ndeko/ui/button' };
    let variantCode = 'ButtonVariant::Default';
    let sizeCode = 'ButtonSize::Default';
    let classProp = null;
    const passed = [];
    for (const { name, initializer } of this.attributesOf(jsx.attributes)) {
      if (name === 'onClick') {
        passed.push(this.renderClick(binding, initializer, context));
        continue;
      }
      const buttonParsed = this.attributeValue(initializer, context);
      if (name === 'variant') {
        variantCode = this.enumProp(buttonBinding, name, buttonBinding.props.variant, buttonParsed).code;
        continue;
      }
      if (name === 'size') {
        sizeCode = this.enumProp(buttonBinding, name, buttonBinding.props.size, buttonParsed).code;
        continue;
      }
      if (name === 'className') {
        classProp = this.textProp(buttonParsed, name);
        continue;
      }
      const buttonProp = prop.buttonProps?.[name];
      if (buttonProp !== undefined) {
        passed.push(this.renderButtonBool(binding, name, buttonProp, buttonParsed));
        continue;
      }
      const isAriaOrData = /^(aria|data)-[a-z0-9-]+$/.test(name);
      const passesAttributes = binding.attributes?.leptos === 'attr';
      const isPassed = isAriaOrData && passesAttributes;
      if (!isPassed) {
        skip(`render on ${binding.rust} with ${name} on its Button`);
      }
      passed.push({ kind: 'attr', name, ...this.attrValue(name, buttonParsed) });
    }
    this.useItem(buttonRow.path, 'ButtonVariant');
    this.useItem(buttonRow.path, 'ButtonSize');
    const classes = { classes: 'button_variants' };
    this.useItem(buttonRow.path, classes.classes);
    const variants = `${variantCode}, ${sizeCode}`;
    const merged = this.renderedClasses(classes, variants, classProp);
    const buttonClass = { kind: 'string', rust: prop.rust, expr: merged };
    return [buttonClass, ...passed];
  }

  renderButtonBool(binding, name, rust, parsed) {
    const item = parsed.value;
    const isBool = item !== undefined && item.type === 'bool';
    if (!isBool) {
      skip(`render on ${binding.rust} with ${name} on its Button not a bool`);
    }
    return { kind: 'bool', rust, value: item };
  }

  itemLabelsProp(binding, name, prop, initializer) {
    const expression = initializer?.expression;
    if (expression === undefined) {
      skip(`${name} on ${binding.rust} is not a name`);
    }
    const inner = unwrap(expression);
    if (!ts.isIdentifier(inner)) {
      skip(`${name} on ${binding.rust} set to ${kindName(inner)}`);
    }
    const rows = this.scope.get(inner.text);
    const isComputed = rows !== undefined && rows.kind === 'computed';
    if (isComputed) {
      return this.labelViewProp(binding, name, inner.text, rows);
    }
    const isConstant = rows !== undefined && rows.kind === 'const';
    const isRows = isConstant && rows.type.startsWith('array:struct:');
    if (!isRows) {
      skip(`${name} on ${binding.rust} set to ${inner.text}, which holds no rows`);
    }
    const structName = rows.type.slice('array:struct:'.length);
    const fields = this.structs.get(structName);
    if (fields === undefined) {
      skip(`${name} on ${binding.rust} reads rows of another file`);
    }
    const valueField = fields.get('value');
    const labelField = fields.get('label');
    const hasTextValue = valueField !== undefined && valueField.type === 'str';
    const hasNumberValue = valueField !== undefined && (valueField.type === 'i32' || valueField.type === 'usize');
    const hasValue = hasTextValue || hasNumberValue;
    const hasLabel = labelField !== undefined && labelField.type === 'str';
    const isLabelled = hasValue && hasLabel;
    if (!isLabelled) {
      skip(`${name} on ${binding.rust}: ${structName} has no value and label texts`);
    }
    let valueCode = `row.${valueField.rust}`;
    if (hasNumberValue) {
      valueCode = `row.${valueField.rust}.to_string()`;
    }
    valueField.isRead = true;
    labelField.isRead = true;
    this.useConstant(rows);
    this.useItem(binding.row.path, 'ItemLabel');
    const structModule = this.structModules.get(structName);
    if (structModule !== undefined) {
      this.useItem(structModule, structName);
    }
    const helper = `${rows.rust.toLowerCase()}_item_labels`;
    const rowHelper = `${snake(structName)}_item_label`;
    const rowLines = [
      `fn ${rowHelper}(row: &${structName}) -> ItemLabel {`,
      `    ItemLabel::new(${valueCode}, row.${labelField.rust})`,
      '}',
    ];
    this.addHelper(rowHelper, rowLines.join('\n'));
    const lines = [
      `/// The labels the trigger shows for the values of \`${rows.rust}\`.`,
      `fn ${helper}() -> Vec<ItemLabel> {`,
      `    ${rows.rust}.iter().map(${rowHelper}).collect()`,
      '}',
    ];
    this.addHelper(helper, lines.join('\n'));
    return { kind: 'value', rust: prop.rust, value: value(`${helper}()`, 'vec:ItemLabel') };
  }

  labelViewProp(binding, name, itemsName, computed) {
    const returned = computed.computer.node.body.statements[0].expression;
    const labels = labelViewsOf(returned, this.scope);
    if (labels === null) {
      skip(`${name} on ${binding.rust} set to ${itemsName}, which holds no rows`);
    }
    const rows = this.labelRows(labels.rowsName, itemsName);
    const structName = rows.structName;
    const fields = this.structs.get(structName);
    const valueField = fields.get(labels.valueField);
    const isTextValue = valueField !== undefined && valueField.type === 'str';
    if (!isTextValue) {
      skip(`${itemsName}'s value is not a text field of ${structName}`);
    }
    valueField.isRead = true;
    const rowName = localName(labels.parameter);
    const scope = new Scope(this.scope);
    scope.set(labels.parameter, { kind: 'item', rust: rowName, struct: structName });
    const frame = new Frame([rowName, 'value', 'found', 'rows']);
    const labelContext = { scope, mode: 'list', frame, returns: undefined, inLoop: true, indexName: null };
    const nodes = this.jsxNode(labels.label, labelContext);
    if (nodes.length !== 1) {
      skip(`${itemsName}'s label draws several nodes`);
    }
    const [label] = nodes;
    const helper = this.helperName(snake(`draw_${labels.parameter}_label`));
    const finds = [`let found = ${rows.iterator}.find(|${rowName}| ${rowName}.${valueField.rust} == value);`];
    if (rows.isJoined) {
      finds[0] = `let mut rows = ${rows.iterator};`;
      finds.push(`let found = rows.find(|${rowName}| ${rowName}.${valueField.rust} == value);`);
    }
    const find = finds.join('\n    ');
    const doc = [
      `/// The label the trigger shows for a value of \`${rows.name}\`, or the value`,
    ];
    const outerFrame = this.currentFrame;
    this.currentFrame = frame;
    const bodyLines = frame.lines.map((line) => this.indent(line, 1));
    let lines;
    if (this.isLeptos) {
      const view = this.leptosView(label, 1);
      const last = view.length - 1;
      view[last] = `${view[last]}.into_any()`;
      const head = [`fn ${helper}(value: String) -> AnyView {`, `    ${find}`, `    let Some(${rowName}) = found else {`, '        return value.into_any();', '    };'];
      lines = [...doc, ...head, ...bodyLines, ...view, '}'];
    } else {
      const tagLines = this.dioxusNode(label, 2);
      const head = [`fn ${helper}(value: String) -> Element {`, `    ${find}`, `    let Some(${rowName}) = found else {`, '        return rsx! { "{value}" };', '    };'];
      lines = [...doc, ...head, ...bodyLines, '    rsx! {', ...tagLines, '    }', '}'];
    }
    this.currentFrame = outerFrame;
    this.helpers.push(lines.join('\n'));
    let handed = helper;
    if (this.isLeptos) {
      handed = `Callback::new(${helper})`;
    }
    return { kind: 'value', rust: 'label_view', value: value(handed, 'handler') };
  }

  labelRows(rowsName, itemsName) {
    const rows = this.scope.get(rowsName);
    const isConstant = rows?.kind === 'const' && rows.type.startsWith('array:struct:');
    if (isConstant) {
      this.useConstant(rows);
      const structName = rows.type.slice('array:struct:'.length);
      this.labelStructOf(structName, itemsName);
      return { name: rows.rust, iterator: `${rows.rust}.iter()`, structName, isJoined: false };
    }
    const isComputed = rows?.kind === 'computed';
    if (!isComputed) {
      skip(`${itemsName} maps ${rowsName}, which holds no rows`);
    }
    const joined = joinedListsOf(rows.computer.node.body.statements[0].expression);
    if (joined === null) {
      skip(`${itemsName} maps ${rowsName}, which holds no rows`);
    }
    const outer = this.scope.get(joined.rowsName);
    const isOuterConstant = outer?.kind === 'const' && outer.type.startsWith('array:struct:');
    if (!isOuterConstant) {
      skip(`${rowsName} joins ${joined.rowsName}, which holds no rows`);
    }
    const outerStruct = outer.type.slice('array:struct:'.length);
    const outerFields = this.labelStructOf(outerStruct, itemsName);
    const listField = outerFields.get(joined.field);
    const isList = listField !== undefined && listField.type.startsWith('array:struct:');
    if (!isList) {
      skip(`${rowsName} joins ${outerStruct}.${joined.field}, which holds no rows`);
    }
    listField.isRead = true;
    this.useConstant(outer);
    const structName = listField.type.slice('array:struct:'.length);
    this.labelStructOf(structName, itemsName);
    const outerRow = localName(joined.parameter);
    const iterator = `${outer.rust}.iter().flat_map(|${outerRow}| ${outerRow}.${listField.rust}.iter())`;
    return { name: rows.computer.rust.toUpperCase(), iterator, structName, isJoined: true };
  }

  labelStructOf(structName, itemsName) {
    const fields = this.structs.get(structName);
    if (fields === undefined) {
      skip(`${itemsName} maps rows of another file`);
    }
    return fields;
  }

  numbersProp(binding, name, prop, initializer) {
    const expression = initializer?.expression;
    if (expression === undefined) {
      skip(`${name} on ${binding.rust} is not a list`);
    }
    const inner = unwrap(expression);
    const isArray = ts.isArrayLiteralExpression(inner);
    const isSingleAllowed = prop.single === true;
    const isSingle = !isArray && isSingleAllowed;
    let elements = [];
    if (isArray) {
      elements = [...inner.elements];
    }
    if (isSingle) {
      elements = [inner];
    }
    const isList = isArray || isSingle;
    if (!isList) {
      skip(`${name} on ${binding.rust} set to ${kindName(inner)}`);
    }
    const codes = [];
    for (const element of elements) {
      codes.push(this.numberLiteralCode(binding, name, element));
    }
    const code = `vec![${codes.join(', ')}]`;
    return { kind: 'value', rust: prop.rust, value: value(code, 'vec:f64') };
  }

  numberLiteralCode(binding, name, element) {
    const inner = unwrap(element);
    const isNumber = ts.isNumericLiteral(inner);
    const isMinus = ts.isPrefixUnaryExpression(inner) && inner.operator === K.MinusToken;
    const isNegative = isMinus && ts.isNumericLiteral(inner.operand);
    let digits = null;
    if (isNumber) {
      digits = inner.text;
    }
    if (isNegative) {
      digits = `-${inner.operand.text}`;
    }
    if (digits === null) {
      skip(`${name} on ${binding.rust} lists ${kindName(inner)}`);
    }
    const isWhole = /^-?[0-9]+$/.test(digits);
    if (isWhole) {
      return `${digits}.0`;
    }
    return digits;
  }

  renderClick(binding, initializer, context) {
    const clickProp = binding.props.onClick;
    const takesClick = clickProp !== undefined && clickProp.kind === 'event';
    if (!takesClick) {
      skip(`render on ${binding.rust} with onClick on its element`);
    }
    return this.eventProp(clickProp, 'onClick', initializer, context);
  }

  renderPlainButton(binding, prop, jsx, context) {
    const passed = [];
    if (prop.plain !== undefined) {
      passed.push({ kind: 'bool', rust: prop.plain, value: value('true', 'bool') });
    }
    for (const { name, initializer } of this.attributesOf(jsx.attributes)) {
      if (name === 'onClick') {
        passed.push(this.renderClick(binding, initializer, context));
        continue;
      }
      const parsed = this.attributeValue(initializer, context);
      if (name === 'type') {
        const isButtonType = parsed.literal === 'button';
        if (!isButtonType) {
          skip(`render on ${binding.rust} with a button of type ${parsed.literal}`);
        }
        continue;
      }
      if (name === 'className') {
        passed.push({ kind: 'string', rust: prop.rust, ...this.textProp(parsed, name) });
        continue;
      }
      const isAriaOrData = /^(aria|data)-[a-z0-9-]+$/.test(name);
      const passesAttributes = binding.attributes?.leptos === 'attr';
      const isPassed = isAriaOrData && passesAttributes;
      if (!isPassed) {
        skip(`render on ${binding.rust} with ${name} on its button`);
      }
      passed.push({ kind: 'attr', name, ...this.attrValue(name, parsed) });
    }
    return passed;
  }

  list(call, context) {
    const source = this.listSource(call.expression.expression, context);
    const [callback] = call.arguments;
    const isCallback = call.arguments.length === 1 && (ts.isArrowFunction(callback) || ts.isFunctionExpression(callback));
    if (!isCallback) {
      skip('map with something else than an arrow');
    }
    const { declarations, jsx: body } = this.callbackParts(callback);
    const [itemParameter, indexParameter] = callback.parameters;
    if (callback.parameters.length > 2) {
      skip('map callback with three parameters');
    }
    const rowName = this.rowName(itemParameter, source);
    let outerScope = context.scope;
    if (this.isLeptos) {
      outerScope = this.scope;
    }
    const scope = new Scope(outerScope);
    let captured = [];
    if (this.isLeptos) {
      captured = this.capturedIds(context.scope, scope);
    }
    const fields = [];
    this.bindRow(itemParameter, source, rowName, scope, fields);
    let indexName = null;
    if (indexParameter !== undefined) {
      if (!ts.isIdentifier(indexParameter.name)) {
        skip('map index with a pattern');
      }
      indexName = localName(indexParameter.name.text);
      scope.set(indexParameter.name.text, { kind: 'local', rust: indexName, type: 'i32', isPosition: true });
    }
    let frame = context.frame;
    let mode = context.mode;
    if (this.isLeptos) {
      const fieldNames = fields.map((field) => field.rust);
      const capturedNames = captured.map((entry) => entry.rust);
      frame = new Frame([rowName, indexName, ...fieldNames, ...capturedNames]);
      mode = 'list';
    }
    const hasDeclarations = declarations.length > 0;
    const hasOwnFrame = !this.isLeptos && hasDeclarations;
    if (hasOwnFrame) {
      frame = new Frame([...context.frame.taken, rowName, indexName]);
    }
    const listContext = { scope, mode, frame, returns: undefined, inLoop: true, indexName };
    for (const declaration of declarations) {
      this.derived(declaration, listContext);
    }
    const nodes = this.jsxNode(body, listContext);
    if (nodes.length !== 1) {
      skip('map row with several nodes');
    }
    const [row] = nodes;
    const iterator = this.iteratorOf(source, indexName !== null);
    if (this.isLeptos) {
      return this.leptosList(source, row, rowName, indexName, fields, frame, iterator, context, captured);
    }
    let lines = [];
    if (hasOwnFrame) {
      lines = frame.lines;
    }
    return { type: 'for', pattern: this.dioxusPattern(rowName, indexName), iterator, row, lines };
  }

  capturedIds(componentScope, rowScope) {
    const captured = [];
    const seen = new Set();
    const rowStates = new Map();
    const setters = [];
    let current = componentScope;
    while (current !== null) {
      for (const [name, binding] of current.names) {
        const isShadowed = seen.has(name);
        seen.add(name);
        if (isShadowed) {
          continue;
        }
        const isId = binding.isId === true;
        if (isId) {
          const rowBinding = { kind: 'local', rust: binding.rust, type: 'String', parameterType: 'String' };
          rowBinding.argument = `${binding.rust}.clone()`;
          rowScope.set(name, rowBinding);
          captured.push(rowBinding);
          continue;
        }
        const isPlainLocal = binding.kind === 'local' && binding.isDeref !== true;
        let valueType = binding.type ?? '';
        const isOptional = valueType.startsWith('option:');
        if (isOptional) {
          valueType = valueType.slice('option:'.length);
        }
        const isConstantEnumList = isPlainLocal && String(binding.type).startsWith('array:enum:');
        if (isConstantEnumList) {
          const parameterType = rustType(binding.type);
          const rowBinding = { ...binding, isCaptured: true, used: false, parameterType, argument: binding.rust };
          rowScope.set(name, rowBinding);
          captured.push(rowBinding);
          continue;
        }
        const isEnumList = isPlainLocal && isEnumListType(binding.type ?? '');
        if (isEnumList) {
          const parameterType = rustType(binding.type);
          const rowBinding = { ...binding, isCaptured: true, used: false, parameterType, argument: `${binding.rust}.clone()` };
          rowScope.set(name, rowBinding);
          captured.push(rowBinding);
          continue;
        }
        const isCopyValue = isPlainLocal && isCopyType(valueType);
        if (isCopyValue) {
          const parameterType = rustType(binding.type);
          const rowBinding = { ...binding, isCaptured: true, used: false, parameterType, argument: binding.rust };
          rowScope.set(name, rowBinding);
          captured.push(rowBinding);
          continue;
        }
        const isState = binding.kind === 'state';
        if (isState) {
          const wrapper = binding.signalType ?? 'RwSignal';
          const parameterType = `${wrapper}<${rustType(binding.type)}>`;
          const rowBinding = { ...binding, isCaptured: true, used: false, parameterType, argument: binding.rust };
          rowScope.set(name, rowBinding);
          rowStates.set(binding, rowBinding);
          captured.push(rowBinding);
          continue;
        }
        const isSetter = binding.kind === 'setter';
        if (isSetter) {
          setters.push({ name, binding });
        }
        const isDerived = binding.kind === 'derived';
        if (isDerived) {
          rowScope.set(name, { kind: 'row-derived', rust: binding.rust, node: binding.node, type: binding.type, source: binding });
          continue;
        }
        const isCallbackProp = binding.kind === 'callback-prop';
        if (isCallbackProp) {
          let inner = '()';
          if (binding.param !== null) {
            inner = rustType(binding.param.type);
          }
          const parameterType = `Callback<${inner}>`;
          const rowBinding = { ...binding, isCaptured: true, used: false, parameterType, argument: binding.rust };
          rowBinding.outer = binding;
          rowScope.set(name, rowBinding);
          captured.push(rowBinding);
          continue;
        }
        const isHandler = binding.kind === 'handler';
        if (isHandler) {
          const generic = pascal(binding.rust);
          const spelled = binding.params.map((param) => param.spelled);
          const bound = `Fn(${spelled.join(', ')}) + Copy + Send + Sync + 'static`;
          const rowBinding = { ...binding, isCaptured: true, used: false, parameterType: generic, argument: binding.rust };
          rowBinding.generic = { name: generic, bound };
          rowScope.set(name, rowBinding);
          captured.push(rowBinding);
        }
      }
      current = current.parent;
    }
    for (const { name, binding } of setters) {
      const rowState = rowStates.get(binding.state);
      if (rowState !== undefined) {
        rowScope.set(name, { ...binding, state: rowState });
      }
    }
    return captured;
  }

  callbackParts(callback) {
    const body = callback.body;
    if (isJsx(body)) {
      return { declarations: [], jsx: unwrap(body) };
    }
    if (!ts.isBlock(body)) {
      skip('map callback returning something else than JSX');
    }
    const statements = body.statements;
    const last = statements[statements.length - 1];
    const endsWithJsx = last !== undefined && ts.isReturnStatement(last) && last.expression !== undefined && isJsx(last.expression);
    if (!endsWithJsx) {
      skip('map callback that does not end by returning JSX');
    }
    const declarations = [];
    for (const statement of statements.slice(0, -1)) {
      const isVariables = ts.isVariableStatement(statement);
      const isConst = isVariables && (statement.declarationList.flags & ts.NodeFlags.Const) !== 0;
      if (!isConst) {
        skip(`map callback with ${kindName(statement)}`);
      }
      for (const declaration of statement.declarationList.declarations) {
        if (!ts.isIdentifier(declaration.name)) {
          skip('map callback constant with a pattern');
        }
        declarations.push(declaration);
      }
    }
    return { declarations, jsx: unwrap(last.expression) };
  }

  listSource(node, context) {
    const inner = unwrap(node);
    if (ts.isPropertyAccessExpression(inner)) {
      return this.fieldListSource(inner, context);
    }
    if (!ts.isIdentifier(inner)) {
      skip(`map over ${kindName(inner)}`);
    }
    const binding = context.scope.get(inner.text);
    if (binding === undefined) {
      skip(`map over the unknown ${inner.text}`);
    }
    if (binding.kind === 'chars') {
      return { kind: 'chars', text: binding.source, type: 'char' };
    }
    if (binding.kind === 'chain') {
      return this.chainSource(binding, inner.text);
    }
    const isTextListProp = binding.kind === 'local' && binding.type === 'array:str';
    if (isTextListProp) {
      return { kind: 'texts', array: binding.rust, type: 'str', name: inner.text, isSlice: true };
    }
    const isCountListProp = binding.kind === 'local' && binding.type === 'array:usize';
    if (isCountListProp) {
      return { kind: 'counts', array: binding.rust, type: 'usize', name: inner.text, isSlice: true };
    }
    const isNumberVec = NUMBER_LISTS.has(binding.type);
    const isNumberList = binding.kind === 'local' && isNumberVec;
    if (isNumberList) {
      const element = binding.type.slice('vec:'.length);
      return { kind: 'counts', array: binding.rust, type: element, name: inner.text, isSlice: true };
    }
    const isEnumList = binding.type !== undefined && binding.type.startsWith('array:enum:');
    const isNamedList = binding.kind === 'local' || binding.kind === 'const';
    const isEnumListName = isEnumList && isNamedList;
    if (isEnumListName) {
      if (binding.kind === 'const') {
        this.useConstant(binding);
      }
      const element = binding.type.slice('array:'.length);
      return { kind: 'enums', array: binding.rust, type: element, name: inner.text, isSlice: true };
    }
    const isRowList = binding.type !== undefined && binding.type.startsWith('array:struct:');
    const isRowListProp = binding.kind === 'local' && isRowList;
    if (isRowListProp) {
      const element = binding.type.slice('array:'.length);
      const struct = element.slice('struct:'.length);
      const module = this.structModules.get(struct);
      return { kind: 'structs', array: binding.rust, struct, type: element, name: inner.text, module };
    }
    const isArray = binding.kind === 'const' && binding.type.startsWith('array:');
    if (!isArray) {
      skip(`map over ${inner.text} (${binding.kind})`);
    }
    this.useConstant(binding);
    const element = binding.type.slice('array:'.length);
    const isSlice = binding.isSlice === true;
    if (element === 'str') {
      return { kind: 'texts', array: binding.rust, type: 'str', name: inner.text, isSlice };
    }
    if (element === 'usize') {
      return { kind: 'counts', array: binding.rust, type: 'usize', name: inner.text, isSlice };
    }
    const module = binding.row?.path;
    return { kind: 'structs', array: binding.rust, struct: binding.struct, type: element, name: inner.text, module };
  }

  fieldListSource(node, context) {
    const list = this.expression(node, context);
    if (list.reads.length > 0) {
      skip(`map over ${node.getText(this.source)}, which follows state`);
    }
    const isTexts = list.type === 'array:str';
    if (isTexts) {
      const array = this.parenthesised(list, 9);
      return { kind: 'texts', array, type: 'str', name: node.name.text, isSlice: true };
    }
    const isEnums = list.type.startsWith('array:enum:');
    if (isEnums) {
      const array = this.parenthesised(list, 9);
      const element = list.type.slice('array:'.length);
      return { kind: 'enums', array, type: element, name: node.name.text, isSlice: true };
    }
    const isRows = list.type.startsWith('array:struct:');
    if (!isRows) {
      skip(`map over ${node.getText(this.source)} (${list.type})`);
    }
    const element = list.type.slice('array:'.length);
    const struct = element.slice('struct:'.length);
    const module = this.structModules.get(struct);
    const name = node.name.text;
    const items = `${this.parenthesised(list, 9)}.iter()`;
    return { kind: 'structs', array: null, items, struct, type: element, name, module };
  }

  chainSource(binding, name) {
    const iterators = [];
    for (const part of binding.parts) {
      this.useConstant(part);
      iterators.push(`${part.rust}.iter()`);
    }
    const [first, ...rest] = iterators;
    const chained = rest.map((iterator) => `.chain(${iterator})`);
    const items = `${first}${chained.join('')}`;
    const element = binding.type.slice('array:'.length);
    const module = binding.row?.path;
    return { kind: 'structs', array: null, items, struct: binding.struct, type: element, name, module };
  }

  rowName(parameter, source) {
    if (parameter === undefined) {
      skip('map callback without a parameter');
    }
    if (ts.isIdentifier(parameter.name)) {
      return localName(parameter.name.text);
    }
    if (source.kind === 'structs') {
      const structName = snake(source.struct);
      const keys = parameter.name.elements.map((element) => element.name.getText(this.source));
      const isTakenByField = keys.includes(structName);
      if (isTakenByField) {
        return 'row';
      }
      return structName;
    }
    skip('map row pattern over something else than objects');
  }

  bindRow(parameter, source, rowName, scope, fields) {
    if (ts.isIdentifier(parameter.name)) {
      if (source.kind === 'structs') {
        scope.set(parameter.name.text, { kind: 'item', rust: rowName, struct: source.struct });
        return;
      }
      scope.set(parameter.name.text, { kind: 'local', rust: rowName, type: source.type });
      return;
    }
    if (!ts.isObjectBindingPattern(parameter.name)) {
      skip('map row with an array pattern');
    }
    const structFields = this.structs.get(source.struct);
    for (const element of parameter.name.elements) {
      const hasRename = element.propertyName !== undefined;
      const isPlain = !hasRename && element.initializer === undefined && element.dotDotDotToken === undefined;
      if (!isPlain) {
        skip('map row pattern with renames or defaults');
      }
      const key = element.name.text;
      const field = structFields.get(key);
      if (field === undefined) {
        skip(`no field ${key} on ${source.struct}`);
      }
      field.isRead = true;
      const rust = localName(key);
      const access = `${rowName}.${field.rust}`;
      if (this.isLeptos) {
        const binding = { kind: 'local', rust, type: field.type, used: false };
        fields.push({ rust, access, binding });
        scope.set(key, binding);
        continue;
      }
      scope.set(key, { kind: 'field', code: access, rust: access, type: field.type });
    }
  }

  iteratorOf(source, hasIndex) {
    let items = `${source.array}.iter()`;
    if (source.items !== undefined) {
      items = source.items;
    }
    if (source.kind === 'chars') {
      items = `${source.text}.chars()`;
    }
    const isArrayByValue = source.kind === 'texts' || source.kind === 'counts';
    if (isArrayByValue) {
      items = `${source.array}.into_iter()`;
    }
    const isSlice = source.isSlice === true;
    const isEnumSlice = source.kind === 'enums';
    const isTextListSlice = source.kind === 'texts' && isSlice;
    const isTextSlice = isTextListSlice || isEnumSlice;
    const isCountSlice = source.kind === 'counts' && isSlice;
    if (isCountSlice) {
      items = `${source.array}.iter().copied()`;
    }
    if (isTextSlice) {
      items = `${source.array}.iter().copied()`;
    }
    if (!hasIndex) {
      return items;
    }
    return `(0..).zip(${items})`;
  }

  dioxusPattern(rowName, indexName) {
    if (indexName === null) {
      return rowName;
    }
    return `(${indexName}, ${rowName})`;
  }

  leptosList(source, row, rowName, indexName, fields, frame, iterator, context, captured) {
    let base = `${rowName}_of`;
    const isTaken = this.isNameTaken(base);
    const hasSource = source.name !== undefined;
    if (isTaken && hasSource) {
      const rowStruct = singularPascal(source.name);
      base = `${snake(rowStruct)}_of`;
    }
    const helper = this.helperName(base);
    let rowType = 'char';
    if (source.kind === 'structs') {
      rowType = `&'static ${source.struct}`;
    }
    const namesOtherStruct = source.kind === 'structs' && source.module !== undefined;
    if (namesOtherStruct) {
      this.useItem(source.module, source.struct);
    }
    if (source.kind === 'texts') {
      rowType = "&'static str";
    }
    if (source.kind === 'counts') {
      rowType = source.type;
    }
    if (source.kind === 'enums') {
      rowType = source.type.slice('enum:'.length);
    }
    let parameter = `${rowName}: ${rowType}`;
    if (indexName !== null) {
      parameter = `(${indexName}, ${rowName}): (i32, ${rowType})`;
    }
    const fieldLines = [];
    for (const field of fields) {
      const isUsed = field.binding.used === true;
      if (isUsed) {
        fieldLines.push(`let ${field.rust} = ${field.access};`);
      }
    }
    const outerFrame = this.currentFrame;
    this.currentFrame = frame;
    const view = this.leptosView(row, 1);
    this.currentFrame = outerFrame;
    const lines = [...fieldLines, ...frame.lines];
    const bodyLines = lines.map((line) => this.indent(line, 1));
    const readIds = captured.filter((entry) => entry.used === true);
    const parameters = [parameter];
    for (const entry of readIds) {
      parameters.push(`${entry.rust}: ${entry.parameterType}`);
    }
    const parameterList = parameters.join(', ');
    const generics = readIds.filter((entry) => entry.generic !== undefined);
    const genericNames = generics.map((entry) => entry.generic.name);
    const genericBounds = generics.map((entry) => `${entry.generic.name}: ${entry.generic.bound}`);
    let genericList = '';
    if (generics.length > 0) {
      genericList = `<${genericBounds.join(', ')}>`;
    }
    const captures = genericNames.join(', ');
    const code = [
      `fn ${helper}${genericList}(${parameterList}) -> impl IntoView + use<${captures}> {`,
      ...bodyLines,
      ...view,
      '}',
    ].join('\n');
    this.helpers.push(code);
    const rowsBase = snake(source.name ?? `${rowName}s`);
    const isLazy = context.inContext === true;
    const readsIds = readIds.length > 0;
    const callsHandler = generics.length > 0;
    if (callsHandler) {
      context.frame.handlerMark ??= context.frame.lines.length;
    }
    if (readsIds && isLazy) {
      const rowsName = context.frame.name(rowsBase);
      const storedIds = readIds.filter((entry) => entry.isCaptured !== true);
      const copies = storedIds.map((entry) => `    let ${entry.rust} = StoredValue::new(${entry.rust}.clone());`);
      const clones = readIds.map(lazyArgumentOf);
      const callArguments = ['entry', ...clones].join(', ');
      const closure = [
        '{',
        ...copies,
        '    move || {',
        `        let ${rowsName} = ${iterator}.map(|entry| ${helper}(${callArguments}));`,
        `        ${rowsName}.collect_view()`,
        '    }',
        '}',
      ].join('\n');
      context.frame.lines.push(`let ${rowsName} = ${closure};`);
      return { type: 'value', value: value(rowsName, 'view') };
    }
    if (readsIds) {
      const clones = readIds.map((entry) => entry.argument);
      const callArguments = ['entry', ...clones].join(', ');
      const rows = context.frame.hoist(rowsBase, `${iterator}.map(|entry| ${helper}(${callArguments}))`);
      context.frame.lines.push(`let ${rows} = ${rows}.collect_view();`);
      return { type: 'value', value: value(rows, 'view') };
    }
    if (isLazy) {
      const rowsName = context.frame.name(rowsBase);
      const closure = [
        `move || {`,
        `    let ${rowsName} = ${iterator}.map(${helper});`,
        `    ${rowsName}.collect_view()`,
        '}',
      ].join('\n');
      context.frame.lines.push(`let ${rowsName} = ${closure};`);
      return { type: 'value', value: value(rowsName, 'view') };
    }
    const rows = context.frame.hoist(rowsBase, `${iterator}.map(${helper})`);
    context.frame.lines.push(`let ${rows} = ${rows}.collect_view();`);
    return { type: 'value', value: value(rows, 'view') };
  }

  isNameTaken(name) {
    if (this.helperNames.has(name)) {
      return true;
    }
    if (this.scope.get(name) !== undefined) {
      return true;
    }
    return this.scope.hasRust(name);
  }

  helperName(base) {
    let candidate = base;
    let index = 2;
    while (this.isNameTaken(candidate)) {
      candidate = `${base}_${index}`;
      index += 1;
    }
    this.helperNames.add(candidate);
    return candidate;
  }

  indent(text, depth) {
    const pad = '    '.repeat(depth);
    const lines = text.split('\n');
    const indented = lines.map((line) => padded(line, pad));
    return indented.join('\n');
  }

  leptosView(node, depth) {
    const tree = this.leptosNode(node);
    return this.leptosTreeView(tree, depth);
  }

  leptosTreeView(tree, depth) {
    const pad = '    '.repeat(depth);
    const oneLine = this.leptosOneLine(tree);
    const inlineView = `view! { ${oneLine} }`;
    const fitsInline = oneLine !== null && pad.length + inlineView.length <= 100;
    if (fitsInline) {
      return [`${pad}${inlineView}`];
    }
    const inner = this.leptosLines(tree, depth + 1);
    return [`${pad}view! {`, ...inner, `${pad}}`];
  }

  leptosNode(node) {
    switch (node.type) {
      case 'element':
        return { kind: 'tag', name: node.tag, attrs: this.leptosElementAttrs(node), children: this.leptosChildren(node.children) };
      case 'part': {
        const attrs = this.leptosPartAttrs(node);
        this.partDepth += 1;
        const outerCalls = this.inCalledChildren;
        const outerCalledDepth = this.calledDepth;
        const entersCalled = outerCalls !== true && node.callsChildren === true;
        if (entersCalled) {
          this.calledDepth = this.partDepth;
        }
        this.inCalledChildren = outerCalls === true || node.callsChildren;
        const children = this.leptosChildren(node.children);
        this.inCalledChildren = outerCalls;
        this.calledDepth = outerCalledDepth;
        this.partDepth -= 1;
        return { kind: 'tag', name: node.rust, attrs, children };
      }
      case 'icon':
        return { kind: 'tag', name: node.rust, attrs: this.leptosIconAttrs(node.props), children: [] };
      case 'dynamic-icon':
        return { kind: 'block', code: this.leptosDynamicIcon(node) };
      case 'option':
        return { kind: 'block', code: this.leptosOption(node) };
      case 'when':
        return { kind: 'block', code: this.leptosWhen(node) };
      case 'text':
        return { kind: 'text', code: rustString(node.text) };
      case 'value':
        return { kind: 'block', code: this.leptosValueChild(node.value) };
      case 'view-call':
        return { kind: 'block', code: `{${node.code}}` };
      case 'children':
        return { kind: 'block', code: '{children()}' };
      case 'slot':
        return { kind: 'block', code: `{${node.rust}.as_ref().map(|view| view.run())}` };
      case 'fragment':
        return { kind: 'fragment', children: this.leptosChildren(node.nodes) };
      case 'presence':
        return this.leptosPresence(node);
      case 'swap':
        return this.leptosSwap(node);
      default:
        skip(`Leptos node ${node.type}`);
    }
  }

  leptosPresence(node) {
    const name = node.name;
    const outerCalls = this.inCalledChildren;
    const outerCalledDepth = this.calledDepth;
    if (outerCalls !== true) {
      this.calledDepth = this.partDepth;
    }
    this.inCalledChildren = true;
    const element = this.leptosNode(node.element);
    this.inCalledChildren = outerCalls;
    this.calledDepth = outerCalledDepth;
    element.attrs.push(`style=move || ${name}.style()`);
    element.attrs.push(`node_ref=${name}.node()`);
    const attrs = [`when=move || ${name}.is_mounted()`];
    return { kind: 'tag', name: 'Show', attrs, children: [element] };
  }

  leptosSwap(node) {
    const row = this.swapRowName();
    this.rowComponents.push(this.leptosSwapRow(row, node));
    let key = '|row| row.key';
    if (node.keyType === 'String') {
      key = '|row| row.key.clone()';
    }
    const attrs = [`each=move || ${node.name}.rows()`, `key=${key}`, 'let:row'];
    const rowAttrs = [`${node.itemName}=row.item`, 'presence=row.presence', `motion=${node.motion}`];
    const rowTag = { kind: 'tag', name: row, attrs: rowAttrs, children: [] };
    return { kind: 'tag', name: 'For', attrs, children: [rowTag] };
  }

  leptosSwapRow(row, node) {
    const outerFrame = this.currentFrame;
    this.currentFrame = node.frame;
    const element = this.leptosNode(node.element);
    element.attrs.push('style=move || presence.style()');
    element.attrs.push('node_ref=presence.node()');
    const viewLines = this.leptosTreeView(element, 1);
    this.currentFrame = outerFrame;
    this.useCrate('motion::use_row_presence');
    this.useCrate('motion::PresenceRow');
    const itemType = rustType(node.itemType);
    const parameters = `${node.itemName}: ${itemType}, presence: PresenceRow, motion: Signal<PresenceMotion>`;
    const lines = ['let presence = use_row_presence(presence, motion);', ...node.frame.lines];
    const body = lines.map((line) => this.indent(line, 1)).join('\n');
    return `#[component]\nfn ${row}(${parameters}) -> impl IntoView {\n${body}\n${viewLines.join('\n')}\n}`;
  }

  swapRowName() {
    this.swapRows = (this.swapRows ?? 0) + 1;
    if (this.swapRows === 1) {
      return 'SwapRow';
    }
    return `SwapRow${this.swapRows}`;
  }

  leptosOption(node) {
    if (node.nodes.length !== 1) {
      skip('&& drawing several nodes');
    }
    const outerFrame = this.currentFrame;
    const frame = new Frame([...outerFrame.taken, node.local]);
    this.currentFrame = frame;
    const viewLines = this.leptosView(node.nodes[0], 1);
    this.currentFrame = outerFrame;
    const frameLines = frame.lines.map((line) => this.indent(line, 1));
    const body = [...frameLines, ...viewLines];
    const code = `${node.test.code}.map(|${node.local}| {\n${body.join('\n')}\n})`;
    const hoist = node.hoist ?? node.local;
    const name = outerFrame.hoist(hoist, code);
    return `{${name}}`;
  }

  leptosWhen(node) {
    if (node.nodes.length !== 1) {
      skip('&& drawing several nodes');
    }
    const [drawn] = node.nodes;
    let base = 'view';
    if (drawn.rust !== undefined) {
      base = snake(drawn.rust);
    }
    if (drawn.tag !== undefined) {
      base = drawn.tag;
    }
    const outerFrame = this.currentFrame;
    let condition = this.parenthesised(node.test, 9);
    if (node.followsState !== true) {
      condition = outerFrame.hoist(`shows_${base}`, node.test.code);
    }
    const frame = new Frame([...outerFrame.taken]);
    this.currentFrame = frame;
    const viewLines = this.leptosView(drawn, 1);
    this.currentFrame = outerFrame;
    const frameLines = frame.lines.map((line) => this.indent(line, 1));
    const body = [...frameLines, ...viewLines];
    let code = `${condition}.then(|| {\n${body.join('\n')}\n})`;
    const isClosure = node.isLazy || node.followsState === true;
    if (isClosure) {
      code = `move || ${code}`;
    }
    const name = outerFrame.hoist(base, code);
    return `{${name}}`;
  }

  leptosChildren(children) {
    return children.map((child) => this.leptosNode(child));
  }

  leptosReactive(item, needsText) {
    let code = item.code;
    const isBool = item.type === 'bool';
    if (needsText && isBool) {
      code = `${this.parenthesised(item, 9)}.to_string()`;
    }
    const followsState = item.reads.length > 0;
    if (!followsState) {
      return code;
    }
    const derivedCall = /^([a-z_][a-z0-9_]*)\(\)$/.exec(code);
    if (derivedCall !== null) {
      return derivedCall[1];
    }
    return `move || ${code}`;
  }

  leptosValueChild(item) {
    if (item.type === 'view') {
      return `{${item.code}}`;
    }
    const followsState = item.reads.length > 0;
    if (!followsState) {
      const isOwned = item.type === 'String' && /^[a-z_][a-z0-9_]*$/.test(item.code);
      if (isOwned) {
        return `{${item.code}.clone()}`;
      }
      const isChar = item.type === 'char';
      if (isChar) {
        return `{${item.code}.to_string()}`;
      }
      const isFieldText = item.type === 'str' && /^[A-Za-z_][A-Za-z0-9_]*(\.[a-z_][a-z0-9_]*)+$/.test(item.code);
      const isLocalRoot = /^[a-z_]/.test(item.code);
      const isInPart = this.partDepth > 0;
      const borrowsLocal = isFieldText && isLocalRoot && isInPart;
      if (borrowsLocal) {
        return `{${this.leptosHoisted(item, 'text')}}`;
      }
      if (isFieldText) {
        return `{${item.code}}`;
      }
      const isOwnedText = item.type === 'String';
      const isStoredText = isOwnedText && this.copiesThroughPart();
      if (isStoredText) {
        return `{${this.storedCopy(item.code, 'text')}}`;
      }
      const hoisted = this.leptosHoisted(item, 'text');
      const isCalledAgain = this.inCalledChildren === true;
      const needsCopy = isOwnedText && isCalledAgain;
      if (needsCopy) {
        return `{${hoisted}.clone()}`;
      }
      return `{${hoisted}}`;
    }
    return `{${this.leptosReactive(item, false)}}`;
  }

  copiesThroughPart() {
    const isCalledAgain = this.inCalledChildren === true;
    const isNested = this.partDepth > this.calledDepth;
    return isCalledAgain && isNested;
  }

  storedCopy(code, base) {
    const stored = this.currentFrame.hoist(base, `StoredValue::new(${code})`);
    return `${stored}.get_value()`;
  }

  leptosHoisted(item, base) {
    const isPlain = /^[A-Za-z_][A-Za-z0-9_]*(::[A-Za-z_][A-Za-z0-9_]*)*$/.test(item.code) || /^"/.test(item.code) || /^-?[0-9.]+$/.test(item.code);
    if (isPlain) {
      return item.code;
    }
    return this.currentFrame.hoist(base, item.code);
  }

  leptosAttrValue(attr, base) {
    if (attr.literal !== undefined) {
      return rustString(attr.literal);
    }
    if (attr.flag !== undefined) {
      return this.leptosStaticOrReactive(attr.flag, false, base);
    }
    if (attr.boolText !== undefined) {
      const item = attr.boolText;
      const isLiteral = item.code === 'true' || item.code === 'false';
      if (isLiteral) {
        return rustString(item.code);
      }
      return this.leptosStaticOrReactive(item, true, base);
    }
    if (attr.optionalBoolText !== undefined) {
      const text = optionalFlagText(attr.optionalBoolText);
      return this.leptosHoisted(text, base);
    }
    if (attr.optionalText !== undefined) {
      return this.leptosStaticOrReactive(attr.optionalText, false, base);
    }
    const item = attr.expr;
    return this.leptosStaticOrReactive(item, false, base);
  }

  leptosStaticOrReactive(item, needsText, base) {
    const followsState = item.reads.length > 0;
    if (followsState) {
      return this.leptosReactive(item, needsText);
    }
    let code = item.code;
    if (needsText) {
      code = `${this.parenthesised(item, 9)}.to_string()`;
    }
    const isOwnedName = item.type === 'String' && /^[a-z_][a-z0-9_]*$/.test(code);
    const isStored = item.type === 'String' && this.copiesThroughPart();
    if (isStored && isOwnedName) {
      return this.storedCopy(`${code}.clone()`, base);
    }
    if (isStored) {
      return this.storedCopy(code, base);
    }
    if (isOwnedName) {
      return `${code}.clone()`;
    }
    const hoisted = this.leptosHoisted(value(code, item.type), base);
    const isOwned = item.type === 'String';
    const isCalledAgain = this.inCalledChildren === true;
    const needsCopy = isOwned && isCalledAgain;
    if (needsCopy) {
      return `${hoisted}.clone()`;
    }
    return hoisted;
  }

  leptosElementAttrs(node) {
    const attrs = [];
    for (const attr of node.attrs) {
      if (attr.kind === 'event') {
        attrs.push(`on:${attr.event}=${attr.handler.code}`);
        continue;
      }
      if (attr.kind === 'raw') {
        attrs.push(attr.code);
        continue;
      }
      const base = snake(attr.name.replaceAll('-', '_').replaceAll(':', '_'));
      const isOptionalClass = attr.name === 'class' && attr.optionalText !== undefined;
      if (isOptionalClass) {
        this.useExternal('use leptos::attr::custom::custom_attribute;');
        attrs.push(`{..custom_attribute("class", ${this.leptosAttrValue(attr, base)})}`);
        continue;
      }
      attrs.push(`${attr.name}=${this.leptosAttrValue(attr, base)}`);
    }
    return attrs;
  }

  leptosPartAttrs(node) {
    const attrs = [];
    for (const prop of node.props) {
      attrs.push(this.leptosPartProp(prop));
    }
    return attrs;
  }

  leptosPartProp(prop) {
    switch (prop.kind) {
      case 'enum': {
        if (prop.isCall === true) {
          return `${prop.rust}=${this.currentFrame.hoist(snake(prop.rust), prop.code)}`;
        }
        const followsState = prop.reads !== undefined && prop.reads.length > 0;
        if (followsState) {
          return `${prop.rust}=${this.currentFrame.hoist(snake(prop.rust), derivedSignal(prop.code))}`;
        }
        return `${prop.rust}=${prop.code}`;
      }
      case 'string': {
        if (prop.literal !== undefined) {
          return `${prop.rust}=${rustString(prop.literal)}`;
        }
        const item = prop.expr;
        if (item.reads.length > 0) {
          return `${prop.rust}=${this.currentFrame.hoist(snake(prop.rust.replace('r#', '')), derivedSignal(this.textOf(item)))}`;
        }
        return `${prop.rust}=${this.leptosStaticOrReactive(item, false, snake(prop.rust.replace('r#', '')))}`;
      }
      case 'bool': {
        const item = prop.value;
        if (item.reads.length > 0) {
          return `${prop.rust}=${this.currentFrame.hoist(prop.rust, derivedSignal(item.code))}`;
        }
        return `${prop.rust}=${item.code}`;
      }
      case 'number': {
        const item = prop.value;
        const converted = this.numberProp(prop, item);
        if (item.reads.length > 0) {
          const base = `${this.baseOf(item)}_value`;
          return `${prop.rust}=${this.currentFrame.hoist(base, derivedSignal(converted.code))}`;
        }
        return `${prop.rust}=${this.leptosHoisted(converted, `${this.baseOf(item)}_value`)}`;
      }
      case 'event':
        return `${prop.rust}=${prop.handler.code}`;
      case 'node-ref':
        return `node_ref=${prop.rust}`;
      case 'value': {
        const hoisted = this.leptosHoisted(prop.value, prop.rust);
        const isOwnedText = prop.value.type === 'String';
        const isOwnedList = prop.value.type.startsWith('vec:');
        const isOwned = isOwnedText || isOwnedList;
        const needsCopy = isOwned && this.inCalledChildren === true;
        if (needsCopy) {
          return `${prop.rust}=${hoisted}.clone()`;
        }
        return `${prop.rust}=${hoisted}`;
      }
      case 'view': {
        const tree = this.leptosNode(prop.node);
        const drawn = this.leptosOneLine(tree);
        return `${prop.rust}=|| view! { ${drawn} }`;
      }
      case 'attr': {
        const base = snake(prop.name.replaceAll('-', '_'));
        const attributeName = ident(prop.name);
        return `attr:${attributeName}=${this.leptosAttrValue(prop, base)}`;
      }
      default:
        skip(`Leptos prop ${prop.kind}`);
    }
  }

  numberProp(prop, item) {
    const takesFloat = prop.number === 'f64';
    if (takesFloat) {
      return this.floatLiteral(item);
    }
    const isUnsignedLiteral = prop.number === 'u32' && /^[0-9]+$/.test(item.code);
    if (isUnsignedLiteral) {
      return value(`${item.code}u32`, 'u32');
    }
    return item;
  }

  classCode(prop) {
    if (prop.literal !== undefined) {
      return rustString(prop.literal);
    }
    return prop.expr.code;
  }

  textOf(item) {
    if (item.type === 'str') {
      return `${item.code}.to_string()`;
    }
    return item.code;
  }

  baseOf(item) {
    const name = /^([a-z_][a-z0-9_]*)(\(\)|\.get\(\))?$/.exec(item.code);
    if (name !== null) {
      return name[1];
    }
    const constant = /^([A-Z_][A-Z0-9_]*)$/.exec(item.code);
    if (constant !== null) {
      return constant[1].toLowerCase();
    }
    return 'number';
  }

  leptosIconAttrs(props) {
    const attrs = [];
    for (const prop of props) {
      const followsState = prop.expr !== undefined && prop.expr.reads.length > 0;
      const isReactiveClass = prop.kind === 'class' && followsState;
      if (isReactiveClass) {
        attrs.push(`class=${signalOf(prop.expr)}`);
        continue;
      }
      if (prop.kind === 'class') {
        attrs.push(`class=${this.leptosAttrValue(prop, 'icon_class')}`);
        continue;
      }
      if (prop.kind === 'number') {
        attrs.push(`${prop.rust}=${prop.value.code}`);
        continue;
      }
      if (prop.kind === 'fill') {
        attrs.push(`fill=${this.leptosAttrValue(prop, 'fill')}`);
        continue;
      }
      const base = snake(prop.name.replaceAll('-', '_'));
      attrs.push(`attr:${prop.name}=${this.leptosAttrValue(prop, base)}`);
    }
    return attrs;
  }

  leptosDynamicIcon(node) {
    this.useCrate('icons::IconProps');
    let builder = 'IconProps::builder()';
    for (const prop of node.props) {
      if (prop.kind === 'class') {
        const classValue = this.classCode(prop);
        builder += `.class(${classValue})`;
        continue;
      }
      if (prop.kind === 'number') {
        builder += `.${prop.rust}(${prop.value.code})`;
        continue;
      }
      skip('icon from a list with another attribute than its class');
    }
    let callee = node.code;
    const isField = node.code.includes('.');
    if (isField) {
      callee = `(${node.code})`;
    }
    const call = `${callee}(${builder}.build())`;
    return `{${this.currentFrame.hoist('glyph', call)}}`;
  }

  leptosOneLine(tree) {
    if (tree.kind === 'text' || tree.kind === 'block') {
      return tree.code;
    }
    if (tree.kind === 'fragment') {
      return null;
    }
    const attrs = attributesText(tree.attrs);
    if (tree.children.length === 0) {
      return `<${tree.name}${attrs} />`;
    }
    const hasTag = tree.children.some((child) => child.kind === 'tag');
    if (hasTag) {
      return null;
    }
    const inner = tree.children.map((child) => child.code).join(' ');
    return `<${tree.name}${attrs}>${inner}</${tree.name}>`;
  }

  leptosLines(tree, depth) {
    const pad = '    '.repeat(depth);
    if (tree.kind === 'text' || tree.kind === 'block') {
      return [`${pad}${tree.code}`];
    }
    if (tree.kind === 'fragment') {
      const lines = [];
      for (const child of tree.children) {
        lines.push(...this.leptosLines(child, depth));
      }
      return lines;
    }
    const oneLine = this.leptosOneLine(tree);
    const fits = oneLine !== null && pad.length + oneLine.length <= 100;
    if (fits) {
      return [`${pad}${oneLine}`];
    }
    const lines = [];
    const attrs = attributesText(tree.attrs);
    const isEmpty = tree.children.length === 0;
    let close = '>';
    if (isEmpty) {
      close = ' />';
    }
    const openLine = `${pad}<${tree.name}${attrs}${close}`;
    const openFits = openLine.length <= 100;
    if (openFits) {
      lines.push(openLine);
    } else {
      lines.push(`${pad}<${tree.name}`);
      for (const attr of tree.attrs) {
        lines.push(`${pad}    ${attr}`);
      }
      lines.push(`${pad}${close.trim()}`);
    }
    if (isEmpty) {
      return lines;
    }
    for (const child of tree.children) {
      lines.push(...this.leptosLines(child, depth + 1));
    }
    lines.push(`${pad}</${tree.name}>`);
    return lines;
  }

  dioxusNode(node, depth) {
    const pad = '    '.repeat(depth);
    switch (node.type) {
      case 'element':
        return this.dioxusTag(node.tag, this.dioxusElementAttrs(node), node.children, node.key, depth);
      case 'part':
        return this.dioxusTag(node.rust, this.dioxusPartAttrs(node), node.children, node.key, depth);
      case 'icon':
        return this.dioxusTag(node.rust, this.dioxusIconAttrs(node.props), [], node.key, depth);
      case 'dynamic-icon':
        return [`${pad}{${this.dioxusDynamicIcon(node)}}`];
      case 'view-call':
        return [`${pad}{${node.code}}`];
      case 'children':
        return [`${pad}{children}`];
      case 'slot':
        return [`${pad}{${node.rust}}`];
      case 'fragment': {
        const isKeyed = node.key !== null && node.key !== undefined;
        if (isKeyed) {
          return this.dioxusTag('Fragment', [], node.nodes, node.key, depth);
        }
        const lines = [];
        for (const child of node.nodes) {
          lines.push(...this.dioxusNode(child, depth));
        }
        return lines;
      }
      case 'presence':
        return this.dioxusPresence(node, depth);
      case 'swap':
        return this.dioxusSwap(node, depth);
      case 'when': {
        const lines = [`${pad}if ${node.test.code} {`];
        lines.push(...this.dioxusChildren(node.nodes, depth + 1));
        lines.push(`${pad}}`);
        return lines;
      }
      case 'option': {
        const lines = [`${pad}if let Some(${node.local}) = ${node.test.code} {`];
        this.optionLocals.push(node.local);
        lines.push(...this.dioxusChildren(node.nodes, depth + 1));
        this.optionLocals.pop();
        lines.push(`${pad}}`);
        return lines;
      }
      case 'for': {
        const hasLines = node.lines !== undefined && node.lines.length > 0;
        if (hasLines) {
          return this.dioxusMappedRows(node, depth);
        }
        const lines = [`${pad}for ${node.pattern} in ${node.iterator} {`];
        this.loopDepth += 1;
        lines.push(...this.dioxusNode(node.row, depth + 1));
        this.loopDepth -= 1;
        lines.push(`${pad}}`);
        return lines;
      }
      default:
        skip(`Dioxus node ${node.type}`);
    }
  }

  dioxusPresence(node, depth) {
    const pad = '    '.repeat(depth);
    const name = node.name;
    const element = node.element;
    const attrs = this.dioxusElementAttrs(element);
    attrs.push(`style: ${name}.style()`);
    attrs.push(`"data-ndekoui-presence": ${name}.mark()`);
    attrs.push(`onmounted: move |event| ${name}.on_mounted(event)`);
    const lines = [`${pad}if ${name}.is_mounted() {`];
    lines.push(...this.dioxusTag(element.tag, attrs, element.children, null, depth + 1));
    lines.push(`${pad}}`);
    return lines;
  }

  dioxusSwap(node, depth) {
    const pad = '    '.repeat(depth);
    const row = this.swapRowName();
    this.rowComponents.push(this.dioxusSwapRow(row, node));
    const inner = '    '.repeat(depth + 1);
    return [
      `${pad}for row in ${node.rows} {`,
      `${inner}${row} {`,
      `${inner}    key: "{${node.keyText}}",`,
      `${inner}    ${node.itemName}: row.item,`,
      `${inner}    presence: row.presence,`,
      `${inner}    motion: ${node.motion},`,
      `${inner}}`,
      `${pad}}`,
    ];
  }

  dioxusSwapRow(row, node) {
    const outerFrame = this.currentFrame;
    this.currentFrame = node.frame;
    const element = node.element;
    const attrs = this.dioxusElementAttrs(element);
    attrs.push('style: presence.style()');
    attrs.push('"data-ndekoui-pop": presence.pop_id()');
    attrs.push('"data-ndekoui-presence": presence.mark()');
    attrs.push('onmounted: move |event| presence.on_mounted(event)');
    const tagLines = this.dioxusTag(element.tag, attrs, element.children, null, 2);
    this.currentFrame = outerFrame;
    this.useCrate('motion::use_row_presence');
    this.useCrate('motion::PresenceRow');
    const itemType = rustType(node.itemType);
    const parameters = `${node.itemName}: ${itemType}, presence: PresenceRow, motion: PresenceMotion`;
    const lines = ['let presence = use_row_presence(presence, motion);', ...node.frame.lines];
    const body = lines.map((line) => this.indent(line, 1)).join('\n');
    const view = ['    rsx! {', ...tagLines, '    }'].join('\n');
    return `#[component]\nfn ${row}(${parameters}) -> Element {\n${body}\n${view}\n}`;
  }

  dioxusKeyText(key) {
    const formatString = this.dioxusFormatString(key.code);
    if (formatString !== null) {
      return formatString;
    }
    return this.dioxusFormat([{ type: 'value', value: key }]);
  }

  dioxusMappedRows(node, depth) {
    const pad = '    '.repeat(depth);
    const lines = [`${pad}{`, `${pad}    ${node.iterator}`, `${pad}        .map(|${node.pattern}| {`];
    for (const line of node.lines) {
      lines.push(this.indent(line, depth + 3));
    }
    lines.push(`${pad}            rsx! {`);
    this.loopDepth += 1;
    this.mappedRowsDepth = (this.mappedRowsDepth ?? 0) + 1;
    lines.push(...this.dioxusNode(node.row, depth + 4));
    this.mappedRowsDepth -= 1;
    this.loopDepth -= 1;
    lines.push(`${pad}            }`);
    lines.push(`${pad}        })`);
    lines.push(`${pad}}`);
    return lines;
  }

  dioxusTag(name, attrs, children, key, depth) {
    const pad = '    '.repeat(depth);
    const lines = [`${pad}${name} {`];
    if (key !== null && key !== undefined) {
      lines.push(`${pad}    key: ${this.dioxusKeyText(key)},`);
    }
    for (const attr of attrs) {
      lines.push(`${pad}    ${attr},`);
    }
    lines.push(...this.dioxusChildren(children, depth + 1));
    lines.push(`${pad}}`);
    return lines;
  }

  dioxusChildren(children, depth) {
    const pad = '    '.repeat(depth);
    const lines = [];
    for (const child of children) {
      const isText = child.type === 'text';
      const isInlineValue = child.type === 'value' && this.isFormatName(child.value);
      if (isText || isInlineValue) {
        lines.push(`${pad}${this.dioxusFormat([child])}`);
        continue;
      }
      if (child.type === 'value') {
        const hoisted = this.dioxusHoisted(child.value, 'text');
        lines.push(`${pad}${dioxusChildValue(hoisted, child.value.type)}`);
        continue;
      }
      lines.push(...this.dioxusNode(child, depth));
    }
    return lines;
  }

  isFormatName(item) {
    const isName = /^[a-z_][a-z0-9_]*(\.[a-z_][a-z0-9_]*)*$/.test(item.code);
    const isConstant = /^[A-Z_][A-Z0-9_]*(\.[a-z_][a-z0-9_]*)*$/.test(item.code);
    const isCall = /^[a-z_][a-z0-9_]*\(\)$/.test(item.code);
    const isWholeNumber = item.type === 'i32' || item.type === 'usize';
    const isPrintable = isText(item.type) || isWholeNumber || item.type === 'char' || item.type === 'bool';
    return (isName || isConstant || isCall) && isPrintable;
  }

  dioxusFormat(run) {
    let text = '';
    for (const part of run) {
      if (part.type === 'text') {
        text += formatText(part.text);
        continue;
      }
      const item = part.value;
      if (this.isFormatName(item)) {
        text += `{${item.code}}`;
        continue;
      }
      text += `{${this.dioxusHoisted(item, 'text')}}`;
    }
    return `"${text}"`;
  }

  dioxusHoisted(item, base) {
    const isPlain = /^[A-Za-z_][A-Za-z0-9_]*(\.[a-z_][a-z0-9_]*)*$/.test(item.code) || /^"/.test(item.code);
    if (isPlain) {
      return item.code;
    }
    const isInLoop = this.loopDepth > 0;
    if (isInLoop) {
      return item.code;
    }
    const readsOptionLocal = this.optionLocals.some((local) => readsName(item.code, local));
    if (readsOptionLocal) {
      return item.code;
    }
    return this.currentFrame.hoist(base, item.code);
  }

  dioxusAttrValue(attr, base) {
    if (attr.literal !== undefined) {
      return `"${formatText(attr.literal)}"`;
    }
    if (attr.flag !== undefined) {
      return this.dioxusHoisted(attr.flag, base);
    }
    if (attr.boolText !== undefined) {
      const item = attr.boolText;
      const isLiteral = item.code === 'true' || item.code === 'false';
      if (isLiteral) {
        return `"${item.code}"`;
      }
      return this.dioxusValueText(item, base);
    }
    if (attr.optionalBoolText !== undefined) {
      const text = optionalFlagText(attr.optionalBoolText);
      return this.dioxusHoisted(text, base);
    }
    if (attr.optionalText !== undefined) {
      return this.dioxusHoisted(attr.optionalText, base);
    }
    return this.dioxusValueText(attr.expr, base);
  }

  dioxusValueText(item, base) {
    const isNumberLiteral = /^-?[0-9]+$/.test(item.code);
    if (isNumberLiteral) {
      return `"${item.code}"`;
    }
    const isStringLiteral = /^"/.test(item.code);
    if (isStringLiteral) {
      return item.code;
    }
    const isConstant = /^[A-Z_][A-Z0-9_]*(\.[a-z_][a-z0-9_]*)*$/.test(item.code);
    if (isConstant && item.type === 'str') {
      return item.code;
    }
    const formatString = this.dioxusFormatString(item.code);
    if (formatString !== null) {
      return formatString;
    }
    if (this.isFormatName(item)) {
      return `"{${item.code}}"`;
    }
    const hoisted = this.dioxusHoisted(item, base);
    const isName = /^[a-z_][a-z0-9_]*$/.test(hoisted);
    if (isName && item.type !== 'String' && item.type !== 'style') {
      return `"{${hoisted}}"`;
    }
    return hoisted;
  }

  dioxusFormatString(code) {
    const match = /^format!\("((?:[^"\\]|\\.)*)"((?:, [^,()]+(?:\(\))?)*)\)$/.exec(code);
    if (match === null) {
      return null;
    }
    let args = [];
    const hasArgs = match[2] !== '';
    if (hasArgs) {
      args = match[2].slice(2).split(', ');
    }
    const areNames = args.every((arg) => /^[a-z_][a-z0-9_]*(\.[a-z_][a-z0-9_]*)*(\(\))?$/.test(arg));
    if (!areNames) {
      return null;
    }
    let index = 0;
    const text = match[1].replace(/\{\{|\}\}|\{\}/g, (token) => {
      if (token !== '{}') {
        return token;
      }
      const arg = args[index];
      index += 1;
      return `{${arg}}`;
    });
    return `"${text}"`;
  }

  dioxusElementAttrs(node) {
    const attrs = [];
    for (const attr of node.attrs) {
      if (attr.kind === 'event') {
        attrs.push(`on${attr.event}: ${attr.handler.code}`);
        continue;
      }
      if (attr.kind === 'raw') {
        attrs.push(attr.code);
        continue;
      }
      const base = snake(attr.name.replaceAll('-', '_').replaceAll(':', '_'));
      const key = this.dioxusKey(attr.name, node.isSvg);
      attrs.push(`${key}: ${this.dioxusAttrValue(attr, base)}`);
    }
    return attrs;
  }

  dioxusKey(name, isSvg) {
    const isSvgAria = isSvg && name.startsWith('aria-');
    if (isSvgAria) {
      return JSON.stringify(name);
    }
    return dioxusAttribute(name);
  }

  dioxusPartAttrs(node) {
    const attrs = [];
    for (const prop of node.props) {
      attrs.push(this.dioxusPartProp(prop));
    }
    return attrs;
  }

  dioxusPartProp(prop) {
    switch (prop.kind) {
      case 'enum':
        return `${prop.rust}: ${prop.code}`;
      case 'string': {
        if (prop.literal !== undefined) {
          return `${prop.rust}: "${formatText(prop.literal)}"`;
        }
        return `${prop.rust}: ${this.dioxusValueText(prop.expr, snake(prop.rust.replace('r#', '')))}`;
      }
      case 'bool':
        return `${prop.rust}: ${this.dioxusHoisted(prop.value, prop.rust)}`;
      case 'number': {
        const item = prop.value;
        const converted = this.numberProp(prop, item);
        const isLiteral = /^-?[0-9.]+$/.test(converted.code);
        if (isLiteral) {
          return `${prop.rust}: ${converted.code}`;
        }
        return `${prop.rust}: ${this.dioxusHoisted(converted, `${this.baseOf(item)}_value`)}`;
      }
      case 'event':
        return `${prop.rust}: ${prop.handler.code}`;
      case 'node-ref':
        return `onmounted: move |event: MountedEvent| ${prop.rust}.set(Some(event.data()))`;
      case 'value':
        return `${prop.rust}: ${this.dioxusHoisted(prop.value, prop.rust)}`;
      case 'view': {
        const icon = prop.node;
        const attrs = this.dioxusIconAttrs(icon.props);
        if (attrs.length === 0) {
          return `${prop.rust}: rsx! { ${icon.rust} {} }`;
        }
        const attrText = attrs.join(', ');
        return `${prop.rust}: rsx! { ${icon.rust} { ${attrText} } }`;
      }
      case 'attr': {
        const base = snake(prop.name.replaceAll('-', '_'));
        let attributeName = dioxusAttribute(prop.name);
        if (prop.quoted === true) {
          attributeName = JSON.stringify(prop.name);
        }
        return `${attributeName}: ${this.dioxusAttrValue(prop, base)}`;
      }
      default:
        skip(`Dioxus prop ${prop.kind}`);
    }
  }

  dioxusIconAttrs(props) {
    const attrs = [];
    for (const prop of props) {
      if (prop.kind === 'class') {
        attrs.push(`class: ${this.dioxusAttrValue(prop, 'icon_class')}`);
        continue;
      }
      if (prop.kind === 'number') {
        attrs.push(`${prop.rust}: ${prop.value.code}`);
        continue;
      }
      if (prop.kind === 'fill') {
        attrs.push(`fill: ${this.dioxusAttrValue(prop, 'fill')}`);
        continue;
      }
      const base = snake(prop.name.replaceAll('-', '_'));
      attrs.push(`${dioxusAttribute(prop.name)}: ${this.dioxusAttrValue(prop, base)}`);
    }
    return attrs;
  }

  dioxusDynamicIcon(node) {
    this.useCrate('icons::IconProps');
    const fields = [];
    for (const prop of node.props) {
      if (prop.kind === 'class') {
        const classValue = this.classCode(prop);
        fields.push(`class: Some(${classValue}.to_string())`);
        continue;
      }
      if (prop.kind === 'number') {
        fields.push(`${prop.rust}: Some(${prop.value.code})`);
        continue;
      }
      skip('icon from a list with another attribute than its class');
    }
    const isField = node.code.includes('.');
    let callee = node.code;
    if (isField) {
      callee = `(${node.code})`;
    }
    if (fields.length === 0) {
      return `${callee}(IconProps::default())`;
    }
    const isInRowClosure = (this.mappedRowsDepth ?? 0) > 0;
    if (isInRowClosure) {
      return `${callee}(${this.dioxusIconBuilder(node)})`;
    }
    return `${callee}(IconProps { ${fields.join(', ')}, ..Default::default() })`;
  }

  dioxusIconBuilder(node) {
    const setters = [];
    for (const prop of node.props) {
      if (prop.kind === 'class') {
        setters.push(`.class(${this.classCode(prop)})`);
        continue;
      }
      setters.push(`.${prop.rust}(${prop.value.code})`);
    }
    return `IconProps::builder()${setters.join('')}.build()`;
  }

  render(components) {
    this.rowComponents = [];
    const componentCodes = [];
    for (const component of components) {
      const code = this.componentCode(component);
      componentCodes.push(code);
    }
    const declarations = this.moduleDeclarations();
    const items = this.moduleItems();
    const hasComponents = components.length > 0;
    const hasHelpers = this.helpers.length > 0;
    this.drawsViews = hasComponents || hasHelpers;
    const uses = this.useLines();
    const sections = [declarations, uses, ...items, ...this.helpers, ...componentCodes, ...this.rowComponents];
    const written = sections.filter((section) => section !== '');
    const text = `${written.join('\n\n')}\n`;
    const resolved = this.resolveFieldInits(text);
    return this.markUnbuiltVariants(resolved);
  }

  markUnbuiltVariants(text) {
    let marked = text;
    for (const { name, variants } of this.privateEnums) {
      for (const variant of Object.values(variants)) {
        const isBuilt = variantIsBuilt(marked, name, variant);
        if (isBuilt) {
          continue;
        }
        const declaration = new RegExp(`(enum ${name} \\{[^}]*?\\n)(    ${variant},)`);
        const attribute = `    #[allow(dead_code, reason = "listed by React's type, never built here")]\n`;
        marked = marked.replace(declaration, `$1${attribute}$2`);
      }
    }
    return marked;
  }

  moduleDeclarations() {
    const names = [...this.childModules].sort();
    const lines = names.map((name) => `pub mod ${name};`);
    return lines.join('\n');
  }

  propLines(props) {
    const lines = [];
    for (const prop of props) {
      if (!prop.isClass) {
        continue;
      }
      const isRead = prop.binding.used === true;
      if (!isRead) {
        continue;
      }
      if (this.isLeptos) {
        lines.push('let caller_classes = move || {\n    let caller_class = class.get();\n    caller_class.unwrap_or_default()\n};');
        continue;
      }
      lines.push('let caller_classes = class.unwrap_or_default();');
    }
    return lines;
  }

  childrenParameter() {
    if (this.isLeptos) {
      return 'children: Children';
    }
    return 'children: Element';
  }

  slotParameter(prop) {
    if (this.isLeptos) {
      return `#[prop(into, optional)] ${prop.rust}: Option<ViewFn>`;
    }
    return `${prop.rust}: Option<Element>`;
  }

  optionalAttribute(prop) {
    if (prop.isOptional !== true) {
      return '';
    }
    const hasDefault = prop.defaultCode !== undefined;
    if (hasDefault && this.isLeptos) {
      return `#[prop(default = ${prop.defaultCode})] `;
    }
    if (hasDefault) {
      return `#[props(default = ${prop.defaultCode})] `;
    }
    if (this.isLeptos) {
      return '#[prop(optional)] ';
    }
    return '';
  }

  parameterText(props) {
    const parameters = [];
    for (const prop of props) {
      if (prop.isChildren) {
        parameters.push(this.childrenParameter());
        continue;
      }
      if (prop.isSlot) {
        parameters.push(this.slotParameter(prop));
        continue;
      }
      const isLeptosCallback = prop.isCallback === true && this.isLeptos;
      if (isLeptosCallback) {
        parameters.push(`#[prop(into)] ${prop.rust}: ${prop.spelled}`);
        continue;
      }
      if (!prop.isClass) {
        this.compareStructOf(prop.binding.type);
        const attribute = this.optionalAttribute(prop);
        parameters.push(`${attribute}${prop.rust}: ${prop.spelled}`);
        continue;
      }
      if (this.isLeptos) {
        parameters.push('#[prop(into, optional)] class: MaybeProp<String>');
        continue;
      }
      parameters.push('#[props(into)] class: Option<String>');
    }
    return parameters.join(', ');
  }

  componentCode(component) {
    const { name, states, handlerLines, effectLines, frame, view, props, isDefault, isLocal, branches } = component;
    this.currentFrame = frame;
    let viewLines = null;
    if (this.isLeptos) {
      viewLines = this.leptosView(view, 1);
    } else {
      viewLines = this.dioxusView(view);
    }
    const hasBranches = branches.length > 0;
    if (hasBranches) {
      viewLines = [...this.branchLines(branches), ...this.anyView(viewLines, '')];
    }
    const followsState = this.isLeptos && branches.some((branch) => branch.followsState);
    if (followsState) {
      const inner = viewLines.map((line) => `    ${line}`);
      viewLines = ['    move || {', ...inner, '    }'];
    }
    const bodyLines = [];
    for (const state of states) {
      bodyLines.push(this.stateLine(state));
    }
    const preludeLines = this.withoutSwapOnlyValues(frame);
    const propLines = this.propLines(props);
    const orderedLines = this.orderedBody(bodyLines, preludeLines, handlerLines, frame.handlerMark);
    const keptLines = orderedLines.filter((line) => line !== null);
    const lines = [...propLines, ...keptLines, ...effectLines];
    const description = this.input.description;
    let docs = '';
    const hasDescription = isDefault && Boolean(description);
    if (hasDescription) {
      docs = docLines(description);
    }
    const returnType = this.texts.returnType;
    const parameters = this.parameterText(props);
    const body = lines.map((line) => this.indent(line, 1)).join('\n');
    let separator = '\n';
    if (body === '') {
      separator = '';
    }
    const visibility = visibilityOf(!isLocal);
    return `${docs}#[component]\n${visibility}fn ${name}(${parameters}) -> ${returnType} {\n${body}${separator}${viewLines.join('\n')}\n}`;
  }

  branchLines(branches) {
    const lines = [];
    for (const branch of branches) {
      lines.push(`    if ${branch.test.code} {`);
      let viewLines = null;
      if (this.isLeptos) {
        viewLines = this.leptosView(branch.view, 2);
      } else {
        const inner = this.dioxusNode(branch.view, 3);
        viewLines = ['        rsx! {', ...inner, '        }'];
      }
      const returned = this.anyView(viewLines, ';');
      const [first, ...rest] = returned;
      const indent = first.match(/^ */)[0];
      const statement = `${indent}return ${first.trimStart()}`;
      lines.push(statement, ...rest);
      lines.push('    }');
    }
    return lines;
  }

  anyView(viewLines, ending) {
    const head = viewLines.slice(0, -1);
    const last = viewLines[viewLines.length - 1];
    let erased = last;
    if (this.isLeptos) {
      erased = `${last}.into_any()`;
    }
    return [...head, `${erased}${ending}`];
  }

  withoutSwapOnlyValues(frame) {
    const lines = frame.lines.slice(0, frame.lines.length);
    for (const source of this.swapDerivedSources) {
      const binding = source.binding;
      const isHere = source.frame === frame;
      const isUnread = !isDerivedKept(binding);
      const isItsLine = lines[binding.order]?.startsWith(`let ${binding.rust} = `) === true;
      const isSwapOnly = isHere && isUnread && isItsLine;
      if (isSwapOnly) {
        lines[binding.order] = null;
      }
    }
    return lines;
  }

  orderedBody(stateLines, frameLines, handlerLines, handlerMark) {
    const handlerStart = handlerMark ?? frameLines.length;
    const beforeHandlers = frameLines.slice(0, handlerStart);
    const afterHandlers = frameLines.slice(handlerStart);
    return [...stateLines, ...beforeHandlers, ...handlerLines, ...afterHandlers];
  }

  stateLine(state) {
    if (this.isLeptos) {
      if (state.spelled !== null) {
        return `let ${state.rust}: RwSignal<${state.spelled}> = RwSignal::new(${state.start});`;
      }
      return `let ${state.rust} = RwSignal::new(${state.start});`;
    }
    let binding = `let ${state.rust}`;
    if (state.isSet) {
      binding = `let mut ${state.rust}`;
    }
    let start = `|| ${state.start}`;
    if (state.startFunction !== undefined) {
      start = state.startFunction;
    }
    if (state.spelled !== null) {
      return `${binding}: Signal<${state.spelled}> = use_signal(${start});`;
    }
    return `${binding} = use_signal(${start});`;
  }

  dioxusView(view) {
    const lines = this.dioxusNode(view, 2);
    return ['    rsx! {', ...lines, '    }'];
  }

  compareStructOf(type) {
    if (this.isLeptos) {
      return;
    }
    const name = structNameOf(type);
    if (name === null) {
      return;
    }
    this.comparedStructs.add(name);
  }

  moduleItems() {
    const sorted = [...this.items].sort((first, second) => first.order - second.order);
    const codes = [];
    for (const item of sorted) {
      if (item.struct !== undefined) {
        const { name, fieldTypes, isPublic } = item.struct;
        let structText = this.structCode(name, fieldTypes, isPublic);
        const isCompared = this.comparedStructs.has(name) && !this.isStateCopy(name);
        if (isCompared) {
          structText = `${structText}\n\n${identityEquality(name)}`;
          this.itemComparedStructs.add(name);
        }
        const isRecord = this.recordStructs.has(name);
        if (isRecord) {
          structText = `${structText}\n\n${this.recordGetCode(name, fieldTypes, isPublic)}`;
        }
        const hasConstant = item.code !== undefined;
        if (hasConstant) {
          codes.push(`${structText}\n\n${item.code}`);
          continue;
        }
        codes.push(structText);
        continue;
      }
      if (item.binding !== undefined) {
        if (!item.binding.translated) {
          continue;
        }
        codes.push(item.binding.code);
        continue;
      }
      codes.push(item.code);
    }
    const declared = new Set();
    for (const item of sorted) {
      if (item.struct !== undefined) {
        declared.add(item.struct.name);
      }
    }
    for (const name of [...this.comparedStructs].sort()) {
      const isImported = !declared.has(name);
      const isStateCopy = this.isStateCopy(name);
      const isWritten = this.itemComparedStructs.has(name);
      const writesEquality = isImported && !isStateCopy && !isWritten;
      if (writesEquality) {
        codes.push(identityEquality(name));
        this.itemComparedStructs.add(name);
      }
    }
    return codes;
  }

  crateModules() {
    const modules = new Map();
    const add = (module, name) => {
      const names = modules.get(module) ?? new Set();
      names.add(name);
      modules.set(module, names);
    };
    for (const entry of this.crateUses) {
      const parts = entry.split('::');
      const name = parts.pop();
      const module = parts.join('::');
      add(module, name);
    }
    for (const icon of this.icons) {
      add('icons', icon);
    }
    if (this.needsIconTypes) {
      add('icons', 'Icon');
    }
    const entries = [...modules.entries()];
    return entries.sort(byFirst);
  }

  useLines() {
    const external = [];
    const drawsViews = this.drawsViews === true;
    if (drawsViews) {
      external.push(this.texts.framework);
    }
    const externalUses = [...(this.externalUses ?? [])].sort();
    external.push(...externalUses);
    const modules = this.crateModules();
    for (const [module, nameSet] of modules) {
      const names = [...nameSet].sort();
      const isRoot = module === '';
      if (isRoot) {
        for (const name of names) {
          external.push(`use ${this.crateName}::${name};`);
        }
        continue;
      }
      const path = `${this.crateName}::${module}`;
      if (names.length === 1) {
        external.push(`use ${path}::${names[0]};`);
        continue;
      }
      external.push(`use ${path}::{${names.join(', ')}};`);
    }
    const local = [];
    const relative = [];
    const paths = [...this.itemUses.keys()].sort();
    for (const path of paths) {
      const names = [...this.itemUses.get(path)].sort();
      let modulePath = `crate::components::${path}`;
      let group = local;
      if (isRelativePath(path)) {
        modulePath = path;
        group = relative;
      }
      if (names.length === 1) {
        group.push(`use ${modulePath}::${names[0]};`);
        continue;
      }
      group.push(`use ${modulePath}::{${names.join(', ')}};`);
    }
    const groups = [];
    if (external.length > 0) {
      groups.push(external.join('\n'));
    }
    if (local.length > 0) {
      groups.push(local.join('\n'));
    }
    if (relative.length > 0) {
      groups.push(relative.join('\n'));
    }
    return groups.join('\n\n');
  }
}
