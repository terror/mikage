export class Spring {
  goal: number;
  speed = 0;

  constructor(
    public value: number,
    private readonly pull: number,
    private readonly drag: number
  ) {
    this.goal = value;
  }

  settle() {
    this.speed = 0;
    this.value = this.goal;
  }

  step(seconds: number) {
    this.speed +=
      ((this.goal - this.value) * this.pull - this.speed * this.drag) * seconds;
    this.value += this.speed * seconds;
  }
}
