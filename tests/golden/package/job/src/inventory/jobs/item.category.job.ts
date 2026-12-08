import { Injectable } from '@nestjs/common';
import { CommonJob, QueueService } from '@lumivyatechnology/nest-core';

@Injectable()
export class ItemCategoryJob extends CommonJob {
    constructor(protected readonly queueService: QueueService) {
        super('');
    }

    async handle(data: any) {
        return data;
    }
}
