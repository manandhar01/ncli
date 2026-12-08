// Abstract base: matches *.job.ts but never calls its parent constructor, so
// sync must skip it quietly (it is not under a jobs/ directory).
export abstract class CommonJob {
    constructor(protected readonly type: string) {}
}
