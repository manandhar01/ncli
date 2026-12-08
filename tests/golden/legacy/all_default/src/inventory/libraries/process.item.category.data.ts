import { UnauthorizedException } from '@nestjs/common';
import { OwnershipScope } from '../../common/libraries/ownership.scope';
import { ProcessCommonData } from '../../common/libraries/process.common.data';
import { AddItemCategoryDto } from '../dtos/add.item.category.dto';
import { ItemCategoryEntity } from '../entities/item.category.entity';

export class ProcessItemCategoryData extends ProcessCommonData {
    protected payload: AddItemCategoryDto;

    constructor(private readonly scope: OwnershipScope) {
        super();
    }

    async process(payload: AddItemCategoryDto) {
        this.payload = payload;

        await this.validate();

        return this.create();
    }

    private async create() {
        const record = await this.getOrCreateRecord();
        if (!this.scope.owns(record)) throw new UnauthorizedException();

        this.assignPayloadToRecord(record);
        return record.save();
    }

    private async getOrCreateRecord() {
        if (this.payload.id) return ItemCategoryEntity.first(this.payload.id);

        return this.scope.stamp(ItemCategoryEntity.create());
    }

    private assignPayloadToRecord(_record: ItemCategoryEntity) {}

    private async validate() {
        this.throwExceptionOnError();
    }
}
