const label = `${user?.name ?? 'Guest'} has ${count + 1} items`;
const total = items.reduce((sum, item) => sum + item.price, 0);
const pick = ready ? first : second;
const map = new Map<string, number>();
const config = { retries: 3, onError: (error) => report(error), nested: { deep: true } };
items.forEach(item => console.log(item));
export default function App() {
  return <Button variant="ghost" onClick={() => setOpen(true)}>Open</Button>;
}
class Store {
  load(id: string): void {}
  static create() { return new Store(); }
}
for (const [key, value] of Object.entries(data)) {}
throw new Error('Oops');
